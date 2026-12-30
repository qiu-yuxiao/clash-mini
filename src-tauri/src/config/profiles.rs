use super::{PrfOption, prfitem::PrfItem};
use crate::config::{
    CURRENT_PROFILES_CONFIG_VERSION, IMPLICIT_LEGACY_VERSION, backup_before_migration, migrate_profiles,
};
use crate::utils::{
    dirs::{self, PathBufExec as _},
    help,
};
use anyhow::{Context as _, Result, bail};
use clash_verge_logging::{Type, logging};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Mapping;
use smartstring::alias::String;
use std::collections::HashSet;

/// Define the `profiles.yaml` schema
#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct IProfiles {
    /// 配置格式版本号（**独立**于应用版本号；缺失视为 v1）。
    /// 由 `config::migrate` 负责读取时逐级迁移、写入时落当前版本。
    pub config_version: Option<u32>,

    /// same as PrfConfig.current
    pub current: Option<String>,

    /// profile list
    pub items: Option<Vec<PrfItem>>,
}

/// 清理结果
#[derive(Debug, Clone)]
pub struct CleanupResult {
    pub total_files: usize,
    pub deleted_files: usize,
    pub failed_deletions: usize,
}

macro_rules! patch {
    ($lv: expr, $rv: expr, $key: tt) => {
        if ($rv.$key).is_some() {
            $lv.$key = $rv.$key.to_owned();
        }
    };
}

impl IProfiles {
    // Helper to find and remove an item by uid from the items vec, returning its file name (if any).
    fn take_item_file_by_uid(items: &mut Vec<PrfItem>, target_uid: Option<&str>) -> Option<String> {
        let index = items.iter().position(|item| item.uid.as_deref() == target_uid)?;
        items.remove(index).file
    }

    pub fn new() -> Self {
        let path = match dirs::profiles_path() {
            Ok(p) => p,
            Err(err) => {
                logging!(error, Type::Config, "{err}");
                return Self::default();
            }
        };

        match help::read_yaml::<Self>(&path) {
            Ok(mut profiles) => {
                // 【配置版本迁移】缺失 config_version 视为 v1；逐级迁移并落当前版本。
                // 当前 profiles.yaml 尚无破坏性变更（v1），骨架先就位以便后续扩展。
                // 与 verge.yaml 保持对称：备份成功才迁移，迁移后立即落盘；
                // 备份失败则中止迁移（宁可不迁移也不在无备份时改写用户配置）。
                let from_version = profiles.config_version.unwrap_or(IMPLICIT_LEGACY_VERSION);
                if from_version < CURRENT_PROFILES_CONFIG_VERSION
                    && backup_before_migration(&path, from_version).is_none()
                {
                    logging!(
                        warn,
                        Type::Config,
                        "profiles.yaml 迁移前备份失败，本次跳过迁移（配置保持 v{from_version}，下次启动重试）"
                    );
                } else {
                    let migrated = migrate_profiles(&mut profiles, from_version);
                    profiles.config_version = Some(migrated);
                    if migrated != from_version
                        && let Err(e) = profiles.save_file()
                    {
                        logging!(
                            warn,
                            Type::Config,
                            "配置迁移后写回 profiles.yaml 失败（本次迁移仅在内存生效）: {e}"
                        );
                    }
                }

                let items = profiles.items.get_or_insert_with(Vec::new);
                for item in items.iter_mut() {
                    if item.uid.is_none() {
                        item.uid = Some(help::get_uid("d").into());
                    }
                }
                profiles
            }
            Err(err) => {
                logging!(error, Type::Config, "{err}");
                Self::default()
            }
        }
    }

    pub fn save_file(&self) -> Result<()> {
        help::save_yaml(&dirs::profiles_path()?, self, Some("# Profiles Config for Clash Verge"))
    }

    /// 只修改 current
    pub fn patch_config(&mut self, patch: &Self) {
        if self.items.is_none() {
            self.items = Some(vec![]);
        }

        if let Some(current) = &patch.current
            && let Some(items) = self.items.as_ref()
        {
            let some_uid = Some(current);
            if items.iter().any(|e| e.uid.as_ref() == some_uid) {
                self.current = some_uid.cloned();
            }
        }
    }

    pub const fn get_current(&self) -> Option<&String> {
        self.current.as_ref()
    }

    /// get items ref
    pub const fn get_items(&self) -> Option<&Vec<PrfItem>> {
        self.items.as_ref()
    }

    /// find the item by the uid
    pub fn get_item(&self, uid: impl AsRef<str>) -> Result<&PrfItem> {
        let uid_str = uid.as_ref();

        if let Some(items) = self.items.as_ref() {
            for each in items.iter() {
                if let Some(uid_val) = &each.uid
                    && uid_val.as_str() == uid_str
                {
                    return Ok(each);
                }
            }
        }

        bail!("failed to get the profile item \"uid:{}\"", uid_str);
    }

    /// append new item
    /// if the file_data is some
    /// then should save the data to file
    #[allow(clippy::unused_async)]
    pub async fn append_item(&mut self, item: &mut PrfItem) -> Result<()> {
        if item.itype.as_deref() == Some("remote")
            && item.url.is_some()
            && let Some(items) = &self.items
            && let Some(existing) = items
                .iter()
                .find(|e| e.itype.as_deref() == Some("remote") && e.url == item.url)
        {
            item.uid = existing.uid.clone();
            item.file = existing.file.clone();
        }

        let uid = &item.uid;
        if uid.is_none() {
            bail!("the uid should not be null");
        }

        if let Some(items) = self.items.as_mut()
            && let Some(pos) = items.iter().position(|e| e.uid == *uid)
        {
            items[pos].updated = item.updated;
            items[pos].extra = item.extra;
            if item.name.is_some() {
                items[pos].name = item.name.clone();
            }
            if item.desc.is_some() {
                items[pos].desc = item.desc.clone();
            }
            if item.home.is_some() {
                items[pos].home = item.home.clone();
            }
            items[pos].option = PrfOption::merge(items[pos].option.as_ref(), item.option.as_ref());

            if let Some(file_data) = item.file_data.take() {
                let file = items[pos]
                    .file
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("file field is required in existing item"))?;
                let path = dirs::app_profiles_dir()?.join(file.as_str());
                write_file_if_changed(&path, file_data.as_bytes())
                    .with_context(|| format!("failed to write to file \"{file}\""))?;
            }
            return Ok(());
        }

        // save the file data
        // move the field value after save
        if let Some(file_data) = item.file_data.take() {
            if item.file.is_none() {
                bail!("the file should not be null");
            }

            let file = item
                .file
                .clone()
                .ok_or_else(|| anyhow::anyhow!("file field is required when file_data is provided"))?;
            let path = dirs::app_profiles_dir()?.join(file.as_str());

            write_file_if_changed(&path, file_data.as_bytes())
                .with_context(|| format!("failed to write to file \"{file}\""))?;
        }

        if self.current.is_none() && (item.itype == Some("remote".into()) || item.itype == Some("local".into())) {
            self.current = uid.to_owned();
        }

        if self.items.is_none() {
            self.items = Some(vec![]);
        }

        if let Some(items) = self.items.as_mut() {
            items.push(item.to_owned());
        }

        Ok(())
    }

    /// update the item value
    pub fn patch_item(&mut self, uid: &String, item: &PrfItem) -> Result<()> {
        let mut items = self.items.take().unwrap_or_default();

        for each in items.iter_mut() {
            if each.uid.as_ref() == Some(uid) {
                patch!(each, item, itype);
                patch!(each, item, name);
                patch!(each, item, desc);
                // 安全修复：禁止通过 IPC 修改 file 字段，防止路径穿越攻击
                // file 字段由内部函数维护，前端只需修改 name/desc/url/option 等元数据
                patch!(each, item, url);
                patch!(each, item, selected);
                patch!(each, item, extra);
                patch!(each, item, updated);
                // P1-9: 禁止通过 IPC 持久化 danger_accept_invalid_certs
                let mut sanitized_option = item.option.clone();
                if let Some(ref mut opt) = sanitized_option {
                    opt.danger_accept_invalid_certs = None;
                }
                if sanitized_option.is_some() {
                    each.option = sanitized_option;
                }

                self.items = Some(items);
                return self.save_file();
            }
        }

        self.items = Some(items);
        bail!("failed to find the profile item \"uid:{uid}\"")
    }

    /// be used to update the remote item
    /// only patch `updated` `extra` `file_data`
    #[allow(clippy::unused_async)]
    pub async fn update_item(&mut self, uid: &String, item: &mut PrfItem) -> Result<()> {
        if self.items.is_none() {
            self.items = Some(vec![]);
        }

        // find the item
        let _ = self.get_item(uid)?;

        if let Some(items) = self.items.as_mut() {
            let some_uid = Some(uid.clone());

            for each in items.iter_mut() {
                if each.uid == some_uid {
                    each.extra = item.extra;
                    each.updated = item.updated;
                    each.home = item.home.to_owned();
                    each.option = PrfOption::merge(each.option.as_ref(), item.option.as_ref());
                    // save the file data
                    // move the field value after save
                    if let Some(file_data) = item.file_data.take() {
                        let file = each.file.take();
                        let file =
                            file.unwrap_or_else(|| item.file.take().unwrap_or_else(|| format!("{}.yaml", uid).into()));

                        // the file must exists
                        each.file = Some(file.clone());

                        let path = dirs::app_profiles_dir()?.join(file.as_str());

                        write_file_if_changed(&path, file_data.as_bytes())
                            .with_context(|| format!("failed to write to file \"{file}\""))?;
                    }

                    break;
                }
            }
        }

        self.save_file()
    }

    /// delete item
    /// if delete the current then return true
    pub fn delete_item(&mut self, uid: &String) -> Result<bool> {
        let current = self.current.as_ref().unwrap_or(uid);
        let current = current.clone();
        let delete_uids = {
            let item = self.get_item(uid)?;
            let option = item.option.as_ref();
            option.map_or(Vec::new(), |op| {
                [
                    op.merge.clone(),
                    op.script.clone(),
                    op.rules.clone(),
                    op.proxies.clone(),
                    op.groups.clone(),
                ]
                .into_iter()
                .collect::<Vec<_>>()
            })
        };
        let mut items = self.items.take().unwrap_or_default();

        // remove the main item (if exists) and delete its file
        if let Some(file) = Self::take_item_file_by_uid(&mut items, Some(uid.as_str())) {
            let _ = dirs::app_profiles_dir()?.join(file.as_str()).remove_if_exists();
        }

        for delete_uid in delete_uids {
            if let Some(file) = Self::take_item_file_by_uid(&mut items, delete_uid.as_deref()) {
                let _ = dirs::app_profiles_dir()?.join(file.as_str()).remove_if_exists();
            }
        }

        // delete the original uid
        if current == *uid {
            self.current = None;
            for item in items.iter() {
                if item.itype == Some("remote".into()) || item.itype == Some("local".into()) {
                    self.current = item.uid.clone();
                    break;
                }
            }
        }

        self.items = Some(items);
        self.save_file()?;
        Ok(current == *uid)
    }

    /// 获取current指向的订阅内容
    pub fn current_mapping(&self) -> Result<Mapping> {
        match (self.current.as_ref(), self.items.as_ref()) {
            (Some(current), Some(items)) => {
                if let Some(item) = items.iter().find(|e| e.uid.as_ref() == Some(current)) {
                    let file_path = match item.file.as_ref() {
                        Some(file) => dirs::app_profiles_dir()?.join(file.as_str()),
                        None => bail!("failed to get the file field"),
                    };
                    return help::read_mapping(&file_path);
                }
                bail!("failed to find the current profile \"uid:{current}\"");
            }
            _ => Ok(Mapping::new()),
        }
    }

    /// 判断profile是否是current指向的
    pub fn is_current_profile_index(&self, index: &String) -> bool {
        self.current.as_ref() == Some(index)
    }

    /// 通过 uid 获取名称
    pub fn get_name_by_uid(&self, uid: &String) -> Option<&String> {
        if let Some(items) = &self.items {
            for item in items {
                if item.uid.as_ref() == Some(uid) {
                    return item.name.as_ref();
                }
            }
        }
        None
    }

    /// 清理不再被任何 `remote`/`local` 主订阅引用的孤儿扩展配置项（`merge`/`rules`/`proxies`/`script`/`groups`）。
    /// 全局 `Merge`/`Merge.yaml` 与 `Script`/`Script.js` 以及 `current` 项一律保留。
    pub fn prune_orphaned_enhance_items(&mut self) -> usize {
        let Some(items) = self.items.as_mut() else {
            return 0;
        };

        let mut referenced: HashSet<String> = HashSet::new();
        for item in items.iter() {
            let is_owner = matches!(item.itype.as_deref(), Some("remote" | "local"));
            if !is_owner {
                continue;
            }
            if let Some(opt) = &item.option {
                for uid in [&opt.merge, &opt.script, &opt.rules, &opt.proxies, &opt.groups]
                    .into_iter()
                    .flatten()
                {
                    referenced.insert(uid.clone());
                }
            }
        }

        let current_uid = self.current.as_deref();
        let before = items.len();
        items.retain(|item| {
            let is_enhance = matches!(
                item.itype.as_deref(),
                Some("merge" | "rules" | "proxies" | "script" | "groups")
            );
            if !is_enhance {
                return true;
            }
            let uid = item.uid.as_deref();
            let file = item.file.as_deref();
            let is_global = matches!(uid, Some("Merge" | "Script"))
                || matches!(file, Some("Merge.yaml" | "Script.js"))
                || (current_uid.is_some() && uid == current_uid);
            if is_global {
                return true;
            }
            uid.is_some_and(|u| referenced.contains(u))
        });

        before.saturating_sub(items.len())
    }

    /// 以 app 中的 profile 列表为准，删除不再需要的文件
    pub fn cleanup_orphaned_files(&self) -> Result<()> {
        let profiles_dir = dirs::app_profiles_dir()?;

        if !profiles_dir.exists() {
            return Ok(());
        }

        // 获取所有 active profile 的文件名集合
        let active_files = self.get_all_active_files();

        // 添加全局扩展配置文件到保护列表
        let protected_files = self.get_protected_global_files();

        // 扫描 profiles 目录下的所有文件
        let mut total_files = 0;
        let mut deleted_files = 0;
        let mut failed_deletions = 0;

        for entry in std::fs::read_dir(&profiles_dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            total_files += 1;

            if let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                && Self::is_profile_file(file_name)
            {
                // 检查是否为全局扩展文件
                if protected_files.contains(file_name) {
                    logging!(debug, Type::Config, "保护全局扩展配置文件: {file_name}");
                    continue;
                }

                // 检查是否为活跃文件
                if !active_files.contains(file_name) {
                    match path.to_path_buf().remove_if_exists() {
                        Ok(_) => {
                            deleted_files += 1;
                            logging!(debug, Type::Config, "已清理冗余文件: {file_name}");
                        }
                        Err(e) => {
                            failed_deletions += 1;
                            logging!(warn, Type::Config, "Warning: 清理文件失败: {file_name} - {e}");
                        }
                    }
                }
            }
        }

        let result = CleanupResult {
            total_files,
            deleted_files,
            failed_deletions,
        };

        logging!(
            info,
            Type::Config,
            "Profile 文件清理完成: 总文件数={}, 删除文件数={}, 失败数={}",
            result.total_files,
            result.deleted_files,
            result.failed_deletions
        );

        Ok(())
    }

    /// 不删除全局扩展配置
    fn get_protected_global_files(&self) -> HashSet<String> {
        let mut protected_files = HashSet::new();

        protected_files.insert("Merge.yaml".into());
        protected_files.insert("Script.js".into());

        protected_files
    }

    /// 获取所有 active profile 关联的文件名
    fn get_all_active_files(&self) -> HashSet<&str> {
        let mut active_files: HashSet<&str> = HashSet::new();

        if let Some(items) = &self.items {
            for item in items {
                // 收集所有类型 profile 的文件
                if let Some(file) = &item.file {
                    active_files.insert(file);
                }

                // 对于主 profile 类型（remote/local），还需要收集其关联的扩展文件
                if let Some(itype) = &item.itype
                    && (itype == "remote" || itype == "local")
                    && let Some(option) = &item.option
                {
                    // 收集关联的扩展文件
                    if let Some(merge_uid) = &option.merge
                        && let Ok(merge_item) = self.get_item(merge_uid)
                        && let Some(file) = &merge_item.file
                    {
                        active_files.insert(file);
                    }

                    if let Some(script_uid) = &option.script
                        && let Ok(script_item) = self.get_item(script_uid)
                        && let Some(file) = &script_item.file
                    {
                        active_files.insert(file);
                    }

                    if let Some(rules_uid) = &option.rules
                        && let Ok(rules_item) = self.get_item(rules_uid)
                        && let Some(file) = &rules_item.file
                    {
                        active_files.insert(file);
                    }

                    if let Some(proxies_uid) = &option.proxies
                        && let Ok(proxies_item) = self.get_item(proxies_uid)
                        && let Some(file) = &proxies_item.file
                    {
                        active_files.insert(file);
                    }
                }
            }
        }

        active_files
    }

    /// 检查文件名是否符合 profile 文件的命名规则
    fn is_profile_file(filename: &str) -> bool {
        // 匹配各种 profile 文件格式
        // R12345678.yaml (remote)
        // L12345678.yaml (local)
        // m12345678.yaml (merge)
        // s12345678.js (script)
        // r12345678.yaml (rules)
        // p12345678.yaml (proxies)
        // g12345678.yaml (groups)

        // 正则模式均为硬编码字面量，编译期即可验证；运行期 `Regex::new` 不会失败，
        // 此处 `expect` 是安全的——允许 clippy::expect_used
        #[allow(clippy::expect_used)]
        static REGEX_CACHE: std::sync::LazyLock<[regex::Regex; 4]> = std::sync::LazyLock::new(|| {
            [
                regex::Regex::new(r"^[RL][a-zA-Z0-9]+\.yaml$").expect("profile file pattern"),
                regex::Regex::new(r"^m[a-zA-Z0-9]+\.yaml$").expect("profile file pattern"),
                regex::Regex::new(r"^s[a-zA-Z0-9]+\.js$").expect("profile file pattern"),
                regex::Regex::new(r"^[rpg][a-zA-Z0-9]+\.yaml$").expect("profile file pattern"),
            ]
        });

        REGEX_CACHE.iter().any(|re| re.is_match(filename))
    }
}

// 特殊的Send-safe helper函数，完全避免跨await持有guard
use crate::config::Config;

pub async fn profiles_append_item_safe(item: &mut PrfItem) -> Result<()> {
    Config::profiles()
        .await
        .with_data_modify(|mut profiles| async move {
            profiles.append_item(item).await?;
            Ok((profiles, ()))
        })
        .await
}

pub async fn profiles_append_and_save_item_safe(item: &mut PrfItem) -> Result<()> {
    Config::profiles()
        .await
        .with_data_modify(|mut profiles| async move {
            profiles.append_item(item).await?;
            profiles.save_file()?;
            Ok((profiles, ()))
        })
        .await
}

pub async fn profiles_patch_item_safe(index: &String, item: &PrfItem) -> Result<()> {
    Config::profiles()
        .await
        .with_data_modify(|mut profiles| async move {
            profiles.patch_item(index, item)?;
            Ok((profiles, ()))
        })
        .await
}

pub async fn profiles_delete_item_safe(index: &String) -> Result<bool> {
    Config::profiles()
        .await
        .with_data_modify(|mut profiles| async move {
            let deleted = profiles.delete_item(index)?;
            Ok((profiles, deleted))
        })
        .await
}

pub async fn profiles_save_file_safe() -> Result<()> {
    Config::profiles()
        .await
        .with_data_modify(|profiles| async move {
            profiles.save_file()?;
            Ok((profiles, ()))
        })
        .await
}

pub async fn profiles_draft_update_item_safe(index: &String, item: &mut PrfItem) -> Result<()> {
    Config::profiles()
        .await
        .with_data_modify(|mut profiles| async move {
            profiles.update_item(index, item).await?;
            Ok((profiles, ()))
        })
        .await
}

fn write_file_if_changed<P: AsRef<std::path::Path>>(path: P, content: &[u8]) -> std::io::Result<()> {
    let path = path.as_ref();
    let write_needed = !matches!(std::fs::read(path), Ok(ref existing) if existing == content);
    if write_needed {
        std::fs::write(path, content)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prf_option_never_persists_danger_accept_invalid_certs() {
        let merged = PrfOption::merge(
            Some(&PrfOption {
                danger_accept_invalid_certs: Some(true),
                ..Default::default()
            }),
            Some(&PrfOption {
                danger_accept_invalid_certs: Some(true),
                ..Default::default()
            }),
        );
        assert_eq!(merged.and_then(|o| o.danger_accept_invalid_certs), None);
    }

    #[test]
    fn test_prune_orphaned_enhance_items_keeps_referenced_and_globals() {
        let mut profiles = IProfiles {
            config_version: Some(1),
            current: Some("R_active".into()),
            items: Some(vec![
                PrfItem {
                    uid: Some("Merge".into()),
                    itype: Some("merge".into()),
                    file: Some("Merge.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("Script".into()),
                    itype: Some("script".into()),
                    file: Some("Script.js".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("m_used".into()),
                    itype: Some("merge".into()),
                    file: Some("m_used.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("r_used".into()),
                    itype: Some("rules".into()),
                    file: Some("r_used.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("m_orphan".into()),
                    itype: Some("merge".into()),
                    file: Some("m_orphan.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("r_orphan".into()),
                    itype: Some("rules".into()),
                    file: Some("r_orphan.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("p_orphan".into()),
                    itype: Some("proxies".into()),
                    file: Some("p_orphan.yaml".into()),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("R_active".into()),
                    itype: Some("remote".into()),
                    file: Some("R_active.yaml".into()),
                    option: Some(PrfOption {
                        merge: Some("m_used".into()),
                        rules: Some("r_used".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                PrfItem {
                    uid: Some("L_local".into()),
                    itype: Some("local".into()),
                    file: Some("L_local.yaml".into()),
                    ..Default::default()
                },
            ]),
        };

        let removed = profiles.prune_orphaned_enhance_items();
        assert_eq!(removed, 3);
        let remaining_uids: Vec<&str> = profiles
            .items
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .filter_map(|i| i.uid.as_deref())
            .collect();
        assert_eq!(
            remaining_uids,
            vec!["Merge", "Script", "m_used", "r_used", "R_active", "L_local"]
        );
    }
}
