import { describe, expect, it } from 'vitest'

import { NODE_DELAY_MAX_MS, NODE_DELAY_MIN_MS } from '@/services/delay'
import {
  extractDeepLinkSubscriptionUrl,
  hasRegionHint,
  isDummyNode,
  isIncompleteFilterInput,
  matchNodeFilter,
} from '@/utils/node'
import { shouldCloseStaleProxyConnection } from '@/utils/path-control'
import contract from '@root/tests/contracts/fe-be-parity.json'

describe('FE/BE 共享契约一致性验证', () => {
  it('延迟判定阈值与后端保持一致', () => {
    expect(NODE_DELAY_MIN_MS).toBe(contract.delayThresholds.minMs)
    expect(NODE_DELAY_MAX_MS).toBe(contract.delayThresholds.maxMs)
  })

  it('matchNodeFilter 与后端过滤语义逐条一致', () => {
    for (const item of contract.matchNodeFilter) {
      expect(matchNodeFilter(item.name, item.filter)).toBe(item.expected)
    }
  })

  it('isIncompleteFilterInput 与后端半输入态判定逐条一致', () => {
    for (const item of contract.isIncompleteFilterInput) {
      expect(isIncompleteFilterInput(item.filter)).toBe(item.expected)
    }
  })

  it('hasRegionHint 与后端地区识别逐条一致', () => {
    for (const item of contract.hasRegionHint) {
      expect(hasRegionHint(item.name)).toBe(item.expected)
    }
  })

  it('isDummyNode 与后端广告/说明假节点识别逐条一致', () => {
    for (const item of contract.isDummyNode) {
      expect(isDummyNode(item.name)).toBe(item.expected)
    }
  })

  it('shouldCloseStaleProxyConnection 与后端旧连接清理判定逐条一致', () => {
    for (const item of contract.shouldCloseStaleProxyConnection) {
      expect(
        shouldCloseStaleProxyConnection(item.chains, item.target, item.group),
      ).toBe(item.expected)
    }
  })

  it('extractDeepLinkSubscriptionUrl 与后端深链拆解逐条一致', () => {
    for (const item of contract.extractDeepLinkSubscriptionUrl) {
      expect(extractDeepLinkSubscriptionUrl(item.input)).toBe(item.expected)
    }
  })
})
