use crate::{
    config::{Config, PrfItem, PrfOption, profiles::profiles_draft_update_item_safe},
    core::{CoreManager, handle, validate::ValidationOutcome},
    utils::help::{mask_err, mask_url},
};
use anyhow::{Result, anyhow, bail};
use clash_verge_logging::{Type, logging};
use smartstring::alias::String;
use std::sync::atomic::AtomicBool;

pub static CURRENT_SWITCHING_PROFILE: AtomicBool = AtomicBool::new(false);
const UPDATE_FAILED_EVEN_WITH_CLASH_PREFIX: &str = "update_failed_even_with_clash:";

async fn should_update_profile(uid: &String, ignore_auto_update: bool) -> Result<Option<(String, Option<PrfOption>)>> {
    let profiles = Config::profiles().await;
    let profiles = profiles.latest_arc();
    let item = profiles.get_item(uid)?;
    let is_remote = item.itype.as_ref().is_some_and(|s| s == "remote");

    if !is_remote {
        logging!(info, Type::Config, "[订阅更新] {uid} 不是远程订阅，跳过更新");
        Ok(None)
    } else if item.url.is_none() {
        logging!(warn, Type::Config, "Warning: [订阅更新] {uid} 缺少URL，无法更新");
        bail!("failed to get the profile item url");
    } else if !ignore_auto_update && !item.option.as_ref().and_then(|o| o.allow_auto_update).unwrap_or(true) {
        logging!(info, Type::Config, "[订阅更新] {} 禁止自动更新，跳过更新", uid);
        Ok(None)
    } else {
        logging!(
            info,
            Type::Config,
            "[订阅更新] {} 是远程订阅，URL: {}",
            uid,
            mask_url(
                item.url
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Profile URL is None"))?
            )
        );
        Ok(Some((
            item.url.clone().ok_or_else(|| anyhow::anyhow!("Profile URL is None"))?,
            item.option.clone(),
        )))
    }
}

fn should_skip_proxy_fallback(err: &anyhow::Error) -> bool {
    crate::config::is_non_retryable_profile_http_error(err)
}

fn is_system_proxy_enabled() -> bool {
    sysproxy::Sysproxy::get_system_proxy().is_ok_and(|p| p.enable)
}

fn finalize_update_failure(profile_name: &str, err: &anyhow::Error, is_mannual_trigger: bool) -> Result<bool> {
    let detail = format!("{profile_name} - {}", mask_err(&err.to_string()));
    if is_mannual_trigger {
        Err(anyhow!("{UPDATE_FAILED_EVEN_WITH_CLASH_PREFIX}{detail}"))
    } else {
        if !crate::module::lightweight::is_in_lightweight_mode() {
            handle::Handle::notice_message("update_failed_even_with_clash", detail.clone());
        }
        Err(anyhow!("{detail}"))
    }
}

async fn perform_profile_update(
    uid: &String,
    url: &String,
    opt: Option<&PrfOption>,
    option: Option<&PrfOption>,
    is_mannual_trigger: bool,
) -> Result<bool> {
    logging!(info, Type::Config, "[订阅更新] 开始下载新的订阅内容");
    let mut merged_opt = PrfOption::merge(opt, option);
    let is_current = {
        let profiles = Config::profiles().await;
        profiles.latest_arc().is_current_profile_index(uid)
    };
    let profiles = Config::profiles().await;
    let profiles_arc = profiles.latest_arc();
    let profile_name = profiles_arc
        .get_name_by_uid(uid)
        .cloned()
        .unwrap_or_else(|| String::from("UnKnown Profile"));

    let mut last_err;

    match PrfItem::from_url(url, None, None, merged_opt.as_ref()).await {
        Ok(mut item) => {
            logging!(info, Type::Config, "[订阅更新] 更新订阅配置成功");
            profiles_draft_update_item_safe(uid, &mut item).await?;
            return Ok(is_current);
        }
        Err(err) => {
            if should_skip_proxy_fallback(&err) {
                logging!(
                    warn,
                    Type::Config,
                    "Warning: [订阅更新] 远端返回确定性失效状态，跳过代理回退重试: {}",
                    mask_err(&err.to_string())
                );
                return finalize_update_failure(&profile_name, &err, is_mannual_trigger);
            }
            logging!(
                warn,
                Type::Config,
                "Warning: [订阅更新] 正常更新失败: {}，尝试使用Clash代理更新",
                mask_err(&err.to_string())
            );
            last_err = err;
        }
    }

    merged_opt.get_or_insert_with(PrfOption::default).self_proxy = Some(true);
    merged_opt.get_or_insert_with(PrfOption::default).with_proxy = Some(false);

    match PrfItem::from_url(url, None, None, merged_opt.as_ref()).await {
        Ok(mut item) => {
            logging!(info, Type::Config, "[订阅更新] 使用 Clash代理 更新订阅配置成功");
            profiles_draft_update_item_safe(uid, &mut item).await?;
            handle::Handle::notice_message("update_with_clash_proxy", profile_name);
            drop(last_err);
            return Ok(is_current);
        }
        Err(err) => {
            if should_skip_proxy_fallback(&err) {
                logging!(
                    warn,
                    Type::Config,
                    "Warning: [订阅更新] Clash代理更新返回确定性失效状态，跳过系统代理重试: {}",
                    mask_err(&err.to_string())
                );
                return finalize_update_failure(&profile_name, &err, is_mannual_trigger);
            }
            if !is_system_proxy_enabled() {
                logging!(
                    warn,
                    Type::Config,
                    "Warning: [订阅更新] Clash代理更新失败: {}，系统代理未启用，跳过重试",
                    mask_err(&err.to_string())
                );
                return finalize_update_failure(&profile_name, &err, is_mannual_trigger);
            }
            logging!(
                warn,
                Type::Config,
                "Warning: [订阅更新] Clash代理更新失败: {}，尝试使用系统代理更新",
                mask_err(&err.to_string())
            );
            last_err = err;
        }
    }

    merged_opt.get_or_insert_with(PrfOption::default).self_proxy = Some(false);
    merged_opt.get_or_insert_with(PrfOption::default).with_proxy = Some(true);

    match PrfItem::from_url(url, None, None, merged_opt.as_ref()).await {
        Ok(mut item) => {
            logging!(info, Type::Config, "[订阅更新] 使用 系统代理 更新订阅配置成功");
            profiles_draft_update_item_safe(uid, &mut item).await?;
            handle::Handle::notice_message("update_with_clash_proxy", profile_name);
            drop(last_err);
            return Ok(is_current);
        }
        Err(err) => {
            logging!(
                warn,
                Type::Config,
                "Warning: [订阅更新] 系统代理更新失败: {}，所有重试均已失败",
                mask_err(&err.to_string())
            );
            last_err = err;
        }
    }

    finalize_update_failure(&profile_name, &last_err, is_mannual_trigger)
}

pub async fn update_profile(
    uid: &String,
    option: Option<&PrfOption>,
    auto_refresh: bool,
    ignore_auto_update: bool,
    is_mannual_trigger: bool,
) -> Result<()> {
    logging!(info, Type::Config, "[订阅更新] 开始更新订阅 {}", uid);
    let url_opt = should_update_profile(uid, ignore_auto_update).await?;

    let should_refresh = match url_opt {
        Some((url, opt)) => {
            perform_profile_update(uid, &url, opt.as_ref(), option, is_mannual_trigger).await? && auto_refresh
        }
        None => auto_refresh,
    };

    let cleared_quarantine = if is_mannual_trigger {
        let cleared = crate::utils::node::clear_unverified_https_failures();
        if cleared > 0 {
            logging!(
                info,
                Type::Config,
                "[订阅更新] 手动更新触发：已重置 {} 个未验真节点的历史 HTTPS 验真失败记录",
                cleared
            );
        }
        cleared
    } else {
        0
    };

    if should_refresh {
        logging!(info, Type::Config, "[订阅更新] 更新内核配置");
        match CoreManager::global().update_config_with_force(is_mannual_trigger).await {
            Ok(outcome) if outcome.is_valid() => {
                logging!(info, Type::Config, "[订阅更新] 更新成功");
            }
            Ok(outcome @ (ValidationOutcome::Skipped { .. } | ValidationOutcome::Busy)) if !is_mannual_trigger => {
                logging!(info, Type::Config, "[订阅更新] 本次配置刷新已跳过: {}", outcome);
            }
            Ok(outcome) => {
                let message = outcome.to_string();
                logging!(error, Type::Config, "[订阅更新] 更新失败: {}", message);
                if !is_mannual_trigger && !crate::module::lightweight::is_in_lightweight_mode() {
                    handle::Handle::notice_message("update_failed", message.clone());
                }
                return Err(anyhow!("{message}"));
            }
            Err(err) => {
                logging!(error, Type::Config, "[订阅更新] 更新失败: {}", err);
                if !is_mannual_trigger && !crate::module::lightweight::is_in_lightweight_mode() {
                    handle::Handle::notice_message("update_failed", format!("{err}"));
                }
                return Err(err);
            }
        }
    } else if cleared_quarantine > 0 && !crate::module::lightweight::is_in_lightweight_mode() {
        handle::Handle::refresh_proxies();
    }

    Ok(())
}

/// 增强配置
pub async fn enhance_profiles() -> Result<ValidationOutcome> {
    CoreManager::global().update_config_forced().await
}
