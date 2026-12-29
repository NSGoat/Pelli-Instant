import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { setApi } from '@/lib/api'
import type { CullApi } from '@/lib/contract'
import { requestRawPreview } from './use-raw-preview'

describe('Apple RAW previews', () => {
  const largePreview = vi.fn<CullApi['largePreview']>()
  const decode = vi.fn<() => Promise<void>>()
  beforeEach(() => {
    vi.useFakeTimers()
    largePreview.mockReset()
    decode.mockReset().mockResolvedValue(undefined)
    vi.stubGlobal('Image', class { decode = decode })
    setApi({ largePreview } as unknown as CullApi)
  })
  afterEach(() => {
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it('displays hits without a timer, loading state or render request', async () => {
    largePreview.mockResolvedValue('colour.jpg')
    const show = vi.fn()
    requestRawPreview('project', 'photo', show)
    await vi.advanceTimersByTimeAsync(0)
    expect(largePreview.mock.calls).toEqual([['project', 'photo', 'cached']])
    expect(show.mock.calls).toEqual([[{ status: 'ready', url: 'colour.jpg' }]])
    expect(vi.getTimerCount()).toBe(0)
  })

  it('waits only on misses and skips frames passed during fast navigation', async () => {
    largePreview.mockResolvedValueOnce('').mockResolvedValueOnce('').mockResolvedValue('second.jpg')
    const show = vi.fn()
    const cancel = requestRawPreview('p', 'first', show)
    await vi.advanceTimersByTimeAsync(50)
    cancel()
    requestRawPreview('p', 'second', show)
    await vi.advanceTimersByTimeAsync(99)
    expect(largePreview).toHaveBeenCalledTimes(2)
    expect(show).toHaveBeenLastCalledWith({ status: 'loading' })
    await vi.advanceTimersByTimeAsync(1)
    expect(largePreview).toHaveBeenLastCalledWith('p', 'second', true)
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', url: 'second.jpg' })
  })

  it('does not let a slow render block or overwrite a cached neighbour', async () => {
    let finish!: (url: string) => void
    largePreview.mockResolvedValueOnce('').mockReturnValueOnce(new Promise((resolve) => { finish = resolve })).mockResolvedValueOnce('next.jpg')
    const show = vi.fn()
    const cancel = requestRawPreview('p', 'slow', show)
    await vi.advanceTimersByTimeAsync(100)
    cancel()
    requestRawPreview('p', 'next', show)
    await vi.advanceTimersByTimeAsync(0)
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', url: 'next.jpg' })
    finish('slow.jpg')
    await vi.advanceTimersByTimeAsync(0)
    expect(show).toHaveBeenCalledTimes(2)
  })

  it('replaces an unreadable cached preview once', async () => {
    largePreview.mockResolvedValueOnce('missing.jpg').mockResolvedValueOnce('fresh.jpg')
    decode.mockRejectedValueOnce(new Error('missing'))
    const show = vi.fn()
    requestRawPreview('p', 'photo', show)
    await vi.advanceTimersByTimeAsync(100)
    expect(largePreview).toHaveBeenLastCalledWith('p', 'photo', 'refresh')
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', url: expect.stringContaining('fresh.jpg?rawRefresh=') })
  })
})
