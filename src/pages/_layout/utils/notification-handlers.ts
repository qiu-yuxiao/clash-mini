import { showNotice } from '@/services/notice-service'

export type NetworkHealthStatus =
  | 'network_health::ok'
  | 'network_health::offline'
  | 'network_health::all_dead'

let latestNetworkHealth: NetworkHealthStatus = 'network_health::ok'

export const getLatestNetworkHealth = (): NetworkHealthStatus =>
  latestNetworkHealth

export const broadcastNetworkHealth = (status: NetworkHealthStatus) => {
  latestNetworkHealth = status
  if (typeof window !== 'undefined') {
    window.dispatchEvent(
      new CustomEvent<NetworkHealthStatus>('clash-mini-network-health', {
        detail: status,
      }),
    )
  }
}

export const handleNoticeMessage = (status: string, msg: string) => {
  const handlers: Record<string, () => void> = {
    'import_sub_url::ok': () => {
      showNotice.success(
        'shared.feedback.notifications.importSubscriptionSuccess',
      )
    },
    'import_sub_url::error': () => {
      showNotice.error(msg)
    },
    'set_config::error': () => showNotice.error(msg),
    update_with_clash_proxy: () =>
      showNotice.success(
        'settings.feedback.notifications.updater.withClashProxySuccess',
        msg,
      ),
    update_failed_even_with_clash: () =>
      showNotice.error(
        'settings.feedback.notifications.updater.withClashProxyFailed',
        msg,
      ),
    'reactivate_profiles::error': () => showNotice.error(msg),
    update_failed: () => showNotice.error(msg),
    'config_validate::boot_error': () =>
      showNotice.error('shared.feedback.validation.config.bootFailed', msg),
    'config_validate::core_change': () =>
      showNotice.error(
        'shared.feedback.validation.config.coreChangeFailed',
        msg,
      ),
    'config_validate::error': () =>
      showNotice.error('shared.feedback.validation.config.failed', msg),
    'config_validate::process_terminated': () =>
      showNotice.error('shared.feedback.validation.config.processTerminated'),
    'config_validate::stdout_error': () =>
      showNotice.error('shared.feedback.validation.config.failed', msg),
    'config_validate::script_error': () =>
      showNotice.error('shared.feedback.validation.script.fileError', msg),
    'config_validate::file_not_found': () =>
      showNotice.error('shared.feedback.validation.script.fileNotFound', msg),
    'config_validate::yaml_syntax_error': () =>
      showNotice.error('shared.feedback.validation.yaml.syntaxError', msg),
    'config_validate::yaml_read_error': () =>
      showNotice.error('shared.feedback.validation.yaml.readError', msg),
    'config_validate::yaml_mapping_error': () =>
      showNotice.error('shared.feedback.validation.yaml.mappingError', msg),
    'config_validate::yaml_key_error': () =>
      showNotice.error('shared.feedback.validation.yaml.keyError', msg),
    'config_validate::yaml_error': () =>
      showNotice.error('shared.feedback.validation.yaml.generalError', msg),
    'config_validate::merge_syntax_error': () =>
      showNotice.error('shared.feedback.validation.merge.syntaxError', msg),
    'config_validate::merge_mapping_error': () =>
      showNotice.error('shared.feedback.validation.merge.mappingError', msg),
    'config_validate::merge_key_error': () =>
      showNotice.error('shared.feedback.validation.merge.keyError', msg),
    'config_validate::merge_error': () =>
      showNotice.error('shared.feedback.validation.merge.generalError', msg),
    'config_core::change_success': () =>
      showNotice.success(
        'settings.feedback.notifications.clash.changeSuccess',
        msg,
      ),
    'config_core::change_error': () =>
      showNotice.error(
        'settings.feedback.notifications.clash.changeFailed',
        msg,
      ),
    // BUG-359: 后台监测上报的物理断网 / 全节点超时 / 恢复状态，驱动顶栏活跃节点卡片警示胶囊
    'network_health::ok': () => broadcastNetworkHealth('network_health::ok'),
    'network_health::offline': () =>
      broadcastNetworkHealth('network_health::offline'),
    'network_health::all_dead': () =>
      broadcastNetworkHealth('network_health::all_dead'),
  }

  const handler = handlers[status]
  if (handler) {
    handler()
  } else {
    console.warn(`未处理的通知状态: ${status}`)
  }
}
