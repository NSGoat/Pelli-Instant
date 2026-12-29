import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { setApi } from '@/lib/api'
import type { CullApi } from '@/lib/contract'
import { matchingFrame, requestRawPreview } from './use-raw-preview'

describe('Apple RAW previews', () => {
  const largePreview = vi.fn<CullApi['largePreview']>()
  const decode = vi.fn<() => Promise<void>>()
  beforeEach(() => {
    vi.useFakeTimers()
    largePreview.mockReset()
    decode.mockReset().mockResolvedValue(undefined)
    vi.stubGlobal('Image', class { decode = decode; naturalWidth = 300; naturalHeight = 200 })
    setApi({ largePreview } as unknown as CullApi)
  })
  afterEach(() => {
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it('keeps sensor requests distinct and drops late masks after switching back to JPEG', async () => {
    let complete!: (url: string) => void
    largePreview.mockResolvedValueOnce('').mockReturnValueOnce(new Promise((resolve) => { complete = resolve }))
    const show = vi.fn()
    const cancel = requestRawPreview('p', 'frame', show, true)
    await vi.advanceTimersByTimeAsync(2)
    expect(largePreview.mock.calls).toEqual([['p', 'frame', 'cached', true], ['p', 'frame', true, true]])
    cancel()
    complete('mask.png')
    await vi.advanceTimersByTimeAsync(0)
    expect(show.mock.calls).toEqual([[{ status: 'loading' }]])
  })

  it('allows rounding but rejects a rotated or differently cropped mask', () => {
    expect(matchingFrame(1707 / 2560, 1824 / 2736)).toBe(true)
    expect(matchingFrame(1.5, 2 / 3)).toBe(false)
    expect(matchingFrame(1.5, 4 / 3)).toBe(false)
    expect(matchingFrame(null, 1.5)).toBe(false)
  })

  it('reports a failed sensor decode without requesting a JPEG substitute', async () => {
    const show = vi.fn()
    largePreview.mockResolvedValueOnce('').mockRejectedValueOnce(new Error('unsupported'))
    requestRawPreview('p', 'frame', show, true)
    await vi.advanceTimersByTimeAsync(2)
    expect(show).toHaveBeenLastCalledWith({ status: 'failed' })
    expect(largePreview).toHaveBeenCalledTimes(2)
  })

  it('displays hits without a timer, loading state or render request', async () => {
    largePreview.mockResolvedValue('colour.jpg')
    const show = vi.fn()
    requestRawPreview('project', 'photo', show)
    await vi.advanceTimersByTimeAsync(0)
    expect(largePreview.mock.calls).toEqual([['project', 'photo', 'cached']])
    expect(show.mock.calls).toEqual([[{ status: 'ready', aspect: 1.5, url: 'colour.jpg' }]])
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
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', aspect: 1.5, url: 'second.jpg' })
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
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', aspect: 1.5, url: 'next.jpg' })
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
    expect(show).toHaveBeenLastCalledWith({ status: 'ready', aspect: 1.5, url: expect.stringContaining('fresh.jpg?rawRefresh=') })
  })
})
