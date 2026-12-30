use crate::{config::Config, feat, process::AsyncHandler, singleton, utils::resolve::wait_for_resolve_done};
use anyhow::Result;
use clash_verge_logging::{Type, logging, logging_error};
use parking_lot::{Mutex, RwLock};
use smartstring::alias::String;
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{sync::mpsc, time::timeout};
use tokio_stream::StreamExt as _;
use tokio_util::time::{DelayQueue, delay_queue::Key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerTaskOutcome {
    Success,
    LockBusy,
    Failed,
}

const STAGGER_STEP_SECS: u64 = 15;
const LOCK_BUSY_RETRY_SECS: u64 = 30;
const FAILED_RETRY_BASE_MINUTES: u64 = 2;
const FAILED_RETRY_MAX_MINUTES: u64 = 30;

enum TimerCommand {
    Apply(HashMap<String, u64>),
    RunNow(String),
    TaskFinished(String, TimerTaskOutcome),
    Shutdown,
}

struct TaskState {
    key: Option<Key>,
    interval_minutes: u64,
    running: bool,
    consecutive_failures: u32,
}

impl TaskState {
    const fn new(key: Key, interval_minutes: u64) -> Self {
        Self {
            key: Some(key),
            interval_minutes,
            running: false,
            consecutive_failures: 0,
        }
    }
}

struct SchedulerState {
    queue: DelayQueue<String>,
    tasks: HashMap<String, TaskState>,
    active_uid: Option<String>,
    pending_queue: VecDeque<String>,
}

impl SchedulerState {
    fn new() -> Self {
        Self {
            queue: DelayQueue::new(),
            tasks: HashMap::new(),
            active_uid: None,
            pending_queue: VecDeque::new(),
        }
    }

    fn apply_timer_map(&mut self, new_map: HashMap<String, u64>) {
        self.pending_queue.retain(|uid| new_map.contains_key(uid));
        self.tasks.retain(|uid, state| {
            if new_map.contains_key(uid) {
                return true;
            }

            if let Some(key) = state.key.take() {
                self.queue.remove(&key);
            }
            logging!(debug, Type::Timer, "Removed timer task for uid={}", uid);
            false
        });

        let mut added: Vec<(String, u64)> = Vec::new();
        for (uid, interval_minutes) in new_map {
            if let Some(state) = self.tasks.get_mut(&uid) {
                if state.interval_minutes != interval_minutes {
                    Timer::update_task_interval(&mut self.queue, &uid, state, interval_minutes);
                }
            } else {
                added.push((uid, interval_minutes));
            }
        }
        added.sort_by(|a, b| a.0.cmp(&b.0));

        for (idx, (uid, interval_minutes)) in added.into_iter().enumerate() {
            let stagger = Duration::from_secs(Timer::compute_initial_stagger_secs(idx, interval_minutes));
            let delay = Timer::interval_duration(interval_minutes).saturating_add(stagger);
            let key = self.queue.insert(uid.clone(), delay);
            logging!(
                debug,
                Type::Timer,
                "Added timer task: uid={}, interval={}min, stagger={}s",
                uid,
                interval_minutes,
                stagger.as_secs()
            );
            self.tasks.insert(uid, TaskState::new(key, interval_minutes));
        }
    }

    fn enqueue_or_start(&mut self, uid: String, remove_existing_key: bool) -> Option<String> {
        let state = self.tasks.get_mut(&uid)?;

        if remove_existing_key {
            if let Some(key) = state.key.take() {
                self.queue.remove(&key);
            }
        } else {
            state.key = None;
        }

        if !Timer::mark_task_running(state, &uid, remove_existing_key) {
            return None;
        }

        if self.active_uid.is_none() {
            self.active_uid = Some(uid.clone());
            Some(uid)
        } else {
            self.pending_queue.push_back(uid);
            None
        }
    }

    fn on_task_finished(&mut self, uid: String, outcome: TimerTaskOutcome) -> Option<String> {
        if self.active_uid.as_deref() == Some(uid.as_str()) {
            self.active_uid = None;
        }

        if let Some(state) = self.tasks.get_mut(&uid) {
            state.running = false;
            match outcome {
                TimerTaskOutcome::Success => {
                    state.consecutive_failures = 0;
                }
                TimerTaskOutcome::LockBusy => {}
                TimerTaskOutcome::Failed => {
                    state.consecutive_failures = state.consecutive_failures.saturating_add(1);
                }
            }
            let next_delay = Timer::compute_next_delay(state.interval_minutes, outcome, state.consecutive_failures);
            let key = self.queue.insert(uid, next_delay);
            state.key = Some(key);
        }

        if self.active_uid.is_none() {
            while let Some(next_uid) = self.pending_queue.pop_front() {
                if self.tasks.contains_key(&next_uid) {
                    self.active_uid = Some(next_uid.clone());
                    return Some(next_uid);
                }
            }
        }
        None
    }
}

pub struct Timer {
    command_tx: mpsc::UnboundedSender<TimerCommand>,
    command_rx: Mutex<Option<mpsc::UnboundedReceiver<TimerCommand>>>,
    pub timer_map: Arc<RwLock<HashMap<String, u64>>>,
    pub initialized: AtomicBool,
}

singleton!(Timer, TIMER_INSTANCE);

const DEFAULT_UPDATE_INTERVAL_MINUTES: u64 = 1440;

impl Timer {
    fn new() -> Self {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        Self {
            command_tx,
            command_rx: Mutex::new(Some(command_rx)),
            timer_map: Arc::new(RwLock::new(HashMap::new())),
            initialized: AtomicBool::new(false),
        }
    }

    pub async fn init(&self) -> Result<()> {
        if self
            .initialized
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            logging!(debug, Type::Timer, "Timer already initialized, skipping...");
            return Ok(());
        }

        let command_rx = { self.command_rx.lock().take() };
        if let Some(command_rx) = command_rx {
            let command_tx = self.command_tx.clone();
            AsyncHandler::spawn(move || async move {
                Self::run_scheduler(command_rx, command_tx).await;
            });
        }

        if let Err(e) = self.refresh().await {
            self.initialized.store(false, Ordering::SeqCst);
            logging_error!(Type::Timer, "Failed to initialize timer: {}", e);
            return Err(e);
        }

        {
            let timer_map = self.timer_map.read();
            logging!(debug, Type::Timer, "Registered timer task count: {}", timer_map.len());
            for (uid, interval) in timer_map.iter() {
                logging!(
                    debug,
                    Type::Timer,
                    "Registered timer task: uid={}, interval={}min",
                    uid,
                    interval
                );
            }
        }

        let cur_timestamp = chrono::Local::now().timestamp();
        if let Some(items) = Config::profiles().await.latest_arc().get_items() {
            for item in items.iter() {
                if let Some(option) = item.option.as_ref()
                    && let Some(allow_auto_update) = option.allow_auto_update
                    && allow_auto_update
                    && let Some(uid) = item.uid.as_ref()
                    && let Some(updated) = item.updated
                {
                    let interval = option.update_interval.unwrap_or(DEFAULT_UPDATE_INTERVAL_MINUTES);
                    if interval > 0 && cur_timestamp - updated >= (interval as i64) * 60 {
                        logging!(info, Type::Timer, "Running overdue timer task immediately: uid={}", uid);
                        let _ = self.command_tx.send(TimerCommand::RunNow(uid.clone()));
                    }
                }
            }
        }

        logging!(info, Type::Timer, "Timer initialization completed");
        Ok(())
    }

    pub async fn refresh(&self) -> Result<()> {
        let new_map = self.gen_map().await;

        let mut cache = self.timer_map.write();
        if *cache == new_map {
            logging!(debug, Type::Timer, "No timer changes needed");
            return Ok(());
        }

        logging!(
            info,
            Type::Timer,
            "Refreshing timer tasks map, count: {}",
            new_map.len()
        );
        *cache = new_map.clone();
        drop(cache);

        let _ = self.command_tx.send(TimerCommand::Apply(new_map));

        Ok(())
    }

    async fn gen_map(&self) -> HashMap<String, u64> {
        let mut new_map = HashMap::new();

        if let Some(items) = Config::profiles().await.latest_arc().get_items() {
            for item in items.iter() {
                if let Some(option) = item.option.as_ref()
                    && let Some(allow_auto_update) = option.allow_auto_update
                    && allow_auto_update
                    && let Some(uid) = item.uid.as_ref()
                {
                    let interval = option.update_interval.unwrap_or(DEFAULT_UPDATE_INTERVAL_MINUTES);
                    if interval > 0 {
                        new_map.insert(uid.clone(), interval);
                    }
                }
            }
        }
        new_map
    }

    async fn run_scheduler(
        mut command_rx: mpsc::UnboundedReceiver<TimerCommand>,
        command_tx: mpsc::UnboundedSender<TimerCommand>,
    ) {
        let mut scheduler = SchedulerState::new();

        loop {
            tokio::select! {
                Some(expired) = scheduler.queue.next() => {
                    let uid = expired.into_inner();
                    if let Some(to_start) = scheduler.enqueue_or_start(uid, false) {
                        Self::spawn_update_task(to_start, command_tx.clone());
                    }
                }

                command = command_rx.recv() => {
                    match command {
                        Some(TimerCommand::Apply(new_map)) => {
                            scheduler.apply_timer_map(new_map);
                        }
                        Some(TimerCommand::RunNow(uid)) => {
                            if let Some(to_start) = scheduler.enqueue_or_start(uid, true) {
                                Self::spawn_update_task(to_start, command_tx.clone());
                            }
                        }
                        Some(TimerCommand::TaskFinished(uid, outcome)) => {
                            if let Some(next_uid) = scheduler.on_task_finished(uid, outcome) {
                                Self::spawn_update_task(next_uid, command_tx.clone());
                            }
                        }
                        Some(TimerCommand::Shutdown) => {
                            logging!(info, Type::Timer, "Timer scheduler shutting down");
                            break;
                        }
                        None => break,
                    }
                }
            }
        }
    }

    fn update_task_interval(queue: &mut DelayQueue<String>, uid: &str, state: &mut TaskState, interval_minutes: u64) {
        state.interval_minutes = interval_minutes;

        if let Some(key) = state.key.as_ref() {
            queue.reset(key, Self::interval_duration(interval_minutes));
        } else if !state.running {
            state.key = Some(Self::schedule_task(queue, uid, interval_minutes));
        }

        logging!(
            debug,
            Type::Timer,
            "Updated timer task interval: uid={}, interval={}min",
            uid,
            interval_minutes
        );
    }

    fn mark_task_running(state: &mut TaskState, uid: &str, immediate: bool) -> bool {
        if !state.running {
            state.running = true;
            return true;
        }

        if immediate {
            logging!(
                debug,
                Type::Timer,
                "Timer task already running, skip immediate uid={}",
                uid
            );
        } else {
            logging!(debug, Type::Timer, "Timer task already running, skip uid={}", uid);
        }
        false
    }

    const fn compute_initial_stagger_secs(index: usize, interval_minutes: u64) -> u64 {
        if interval_minutes < 5 {
            return 0;
        }
        let max_stagger = interval_minutes.saturating_mul(30);
        let raw = (index as u64).saturating_mul(STAGGER_STEP_SECS);
        if raw < max_stagger { raw } else { max_stagger }
    }

    const fn compute_next_delay(
        configured_minutes: u64,
        outcome: TimerTaskOutcome,
        consecutive_failures: u32,
    ) -> Duration {
        let configured_secs = configured_minutes.saturating_mul(60);
        match outcome {
            TimerTaskOutcome::Success => Duration::from_secs(configured_secs),
            TimerTaskOutcome::LockBusy => {
                let secs = if LOCK_BUSY_RETRY_SECS < configured_secs {
                    LOCK_BUSY_RETRY_SECS
                } else {
                    configured_secs
                };
                Duration::from_secs(secs)
            }
            TimerTaskOutcome::Failed => {
                if configured_minutes < FAILED_RETRY_BASE_MINUTES {
                    Duration::from_secs(configured_secs)
                } else {
                    let shift = if consecutive_failures > 1 {
                        let raw = consecutive_failures - 1;
                        if raw < 4 { raw } else { 4 }
                    } else {
                        0
                    };
                    let raw_mins = FAILED_RETRY_BASE_MINUTES << shift;
                    let capped_mins = if raw_mins < FAILED_RETRY_MAX_MINUTES {
                        raw_mins
                    } else {
                        FAILED_RETRY_MAX_MINUTES
                    };
                    let final_mins = if capped_mins < configured_minutes {
                        capped_mins
                    } else {
                        configured_minutes
                    };
                    Duration::from_secs(final_mins.saturating_mul(60))
                }
            }
        }
    }

    fn spawn_update_task(uid: String, command_tx: mpsc::UnboundedSender<TimerCommand>) {
        logging!(info, Type::Timer, "Starting timer task: uid={}", uid);
        AsyncHandler::spawn(move || async move {
            use futures::FutureExt as _;
            // RAII 兜底守卫：若任务被取消或异常展开，确保发送 TaskFinished 释放 state.running（BUG-334）
            struct FinishGuard {
                uid: Option<String>,
                tx: mpsc::UnboundedSender<TimerCommand>,
            }
            impl Drop for FinishGuard {
                fn drop(&mut self) {
                    if let Some(uid) = self.uid.take() {
                        let _ = self.tx.send(TimerCommand::TaskFinished(uid, TimerTaskOutcome::Failed));
                    }
                }
            }

            let mut guard = FinishGuard {
                uid: Some(uid.clone()),
                tx: command_tx.clone(),
            };
            let run_fut = std::panic::AssertUnwindSafe(async {
                Self::wait_until_resolve_done(Duration::from_millis(5000)).await;
                Self::async_task(&uid).await
            });
            let outcome = match run_fut.catch_unwind().await {
                Ok(result) => result,
                Err(_) => {
                    logging!(
                        error,
                        Type::Timer,
                        "Timer task panicked for uid={}, recovering state",
                        uid
                    );
                    TimerTaskOutcome::Failed
                }
            };
            if let Some(finished_uid) = guard.uid.take() {
                let _ = command_tx.send(TimerCommand::TaskFinished(finished_uid, outcome));
            }
        });
    }

    const fn interval_duration(interval_minutes: u64) -> Duration {
        Duration::from_secs(interval_minutes.saturating_mul(60))
    }

    fn schedule_task(queue: &mut DelayQueue<String>, uid: &str, interval_minutes: u64) -> Key {
        queue.insert(String::from(uid), Self::interval_duration(interval_minutes))
    }

    pub fn shutdown(&self) {
        let _ = self.command_tx.send(TimerCommand::Shutdown);
        logging!(info, Type::Timer, "Timer shutdown signal sent");
    }

    fn emit_update_event(uid: &String, is_start: bool) {
        if is_start {
            super::handle::Handle::notify_profile_update_started(uid);
        } else {
            super::handle::Handle::notify_profile_update_completed(uid);
        }
    }

    async fn async_task(uid: &String) -> TimerTaskOutcome {
        use crate::feat::CURRENT_SWITCHING_PROFILE;
        use scopeguard::defer;
        use std::sync::atomic::Ordering;

        if CURRENT_SWITCHING_PROFILE
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            logging!(
                info,
                Type::Timer,
                "当前正在进行配置切换或手动更新，延迟重试定时任务: {}",
                uid
            );
            return TimerTaskOutcome::LockBusy;
        }
        defer! {
            CURRENT_SWITCHING_PROFILE.store(false, Ordering::Release);
        }

        let task_start = std::time::Instant::now();
        logging!(debug, Type::Timer, "Running timer task for profile: {}", uid);
        let mut outcome = TimerTaskOutcome::Failed;

        match tokio::time::timeout(std::time::Duration::from_secs(40), async {
            Self::emit_update_event(uid, true);

            let is_current = Config::profiles().await.latest_arc().current.as_ref() == Some(uid);
            logging!(
                debug,
                Type::Timer,
                "Profile {} is current active profile: {}",
                uid,
                is_current
            );

            feat::update_profile(uid, None, is_current, false, false).await
        })
        .await
        {
            Ok(Ok(_)) => {
                logging!(
                    info,
                    Type::Timer,
                    "Timer task completed for uid: {} (took {}ms)",
                    uid,
                    task_start.elapsed().as_millis()
                );
                outcome = TimerTaskOutcome::Success;
            }
            Ok(Err(e)) => logging_error!(Type::Timer, "Failed to update profile uid {}: {}", uid, e),
            Err(_) => logging_error!(Type::Timer, "Timer task timed out for uid: {}", uid),
        }

        Self::emit_update_event(uid, false);
        outcome
    }

    async fn wait_until_resolve_done(max_wait: Duration) {
        let _ = timeout(max_wait, wait_for_resolve_done()).await;
    }
}

#[cfg(test)]
mod tests {
    use super::{SchedulerState, Timer, TimerTaskOutcome};
    use std::collections::HashMap;
    use std::time::Duration;

    #[test]
    fn compute_next_delay_respects_success_lock_busy_and_backoff() {
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Success, 0),
            Duration::from_secs(1440 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::LockBusy, 0),
            Duration::from_secs(30)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 1),
            Duration::from_secs(2 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 2),
            Duration::from_secs(4 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 3),
            Duration::from_secs(8 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 4),
            Duration::from_secs(16 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 5),
            Duration::from_secs(30 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1440, TimerTaskOutcome::Failed, 10),
            Duration::from_secs(30 * 60)
        );
        assert_eq!(
            Timer::compute_next_delay(1, TimerTaskOutcome::Failed, 3),
            Duration::from_secs(60)
        );
        assert_eq!(
            Timer::compute_next_delay(10, TimerTaskOutcome::Failed, 5),
            Duration::from_secs(10 * 60)
        );
    }

    #[test]
    fn compute_initial_stagger_secs_bounds_correctly() {
        assert_eq!(Timer::compute_initial_stagger_secs(0, 1440), 0);
        assert_eq!(Timer::compute_initial_stagger_secs(1, 1440), 15);
        assert_eq!(Timer::compute_initial_stagger_secs(3, 1440), 45);
        assert_eq!(Timer::compute_initial_stagger_secs(5, 4), 0);
        assert_eq!(Timer::compute_initial_stagger_secs(100, 5), 150);
    }

    #[tokio::test]
    async fn scheduler_serializes_concurrent_triggers_and_drops_removed_tasks() {
        let mut scheduler = SchedulerState::new();
        let mut map = HashMap::new();
        map.insert("a".into(), 60);
        map.insert("b".into(), 60);
        map.insert("c".into(), 60);
        scheduler.apply_timer_map(map);

        assert_eq!(scheduler.enqueue_or_start("a".into(), true).as_deref(), Some("a"));
        // 并发触发 b 与 c，均进入 FIFO 队列且不并发启动
        assert_eq!(scheduler.enqueue_or_start("b".into(), true), None);
        assert_eq!(scheduler.enqueue_or_start("c".into(), true), None);
        // 重复触发 b 去重
        assert_eq!(scheduler.enqueue_or_start("b".into(), true), None);

        // 移除仍在排队的 b，保留 a 和 c
        let mut reduced = HashMap::new();
        reduced.insert("a".into(), 60);
        reduced.insert("c".into(), 60);
        scheduler.apply_timer_map(reduced);

        // a 完成后自动跳过已删除的 b，直接拉起 c
        assert_eq!(
            scheduler
                .on_task_finished("a".into(), TimerTaskOutcome::Success)
                .as_deref(),
            Some("c")
        );
        // c 失败后进入退避计数且队列清空
        assert_eq!(scheduler.on_task_finished("c".into(), TimerTaskOutcome::Failed), None);
        assert_eq!(scheduler.tasks.get("c").map(|s| s.consecutive_failures), Some(1));
        assert_eq!(scheduler.active_uid, None);
    }
}
