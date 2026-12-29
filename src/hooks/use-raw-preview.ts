import { useEffect, useState } from 'react'
import { api, currentTransport } from '@/lib/api'
import { isMac } from '@/lib/platform'
import { useAppStore } from '@/store/app-store'

export function supportsRawPreview(): boolean {
  return (isMac() || useAppStore.getState().appInfo?.platform === 'windows') && currentTransport() !== 'mock'
}

type Preview = { status: 'loading' | 'failed' } | { status: 'ready'; url: string; aspect: number }

let pending = Promise.resolve()

export function requestRawPreview(projectId: string, photoId: string, show: (preview: Preview) => void, sensorMask = false) {
  const request = (mode: true | 'cached' | 'refresh') => sensorMask
    ? api().largePreview(projectId, photoId, mode, true)
    : api().largePreview(projectId, photoId, mode)
  let active = true
  let timer: ReturnType<typeof setTimeout> | undefined
  const failed = () => {
    if (active) show({ status: 'failed' })
  }
  const display = async (url: string) => {
    if (!active) return
    if (!url) return failed()
    const image = new Image()
    image.src = url
    await image.decode()
    if (active) show({ status: 'ready', url, aspect: image.naturalWidth / image.naturalHeight })
  }

  const render = (refresh: boolean) => {
    show({ status: 'loading' })
    timer = setTimeout(() => {
      pending = pending.then(async () => {
        if (!active) return
        const url = await request(refresh ? 'refresh' : true)
        await display(refresh && url ? `${url}${url.includes('?') ? '&' : '?'}rawRefresh=${Date.now()}` : url)
      }).catch(failed)
    // The RAW preview already waited for navigation to settle.
    }, sensorMask ? 0 : 100)
  }

  void request('cached').then(async (url) => {
    if (!active) return
    if (!url) return render(false)
    try {
      await display(url)
    } catch {
      if (active) render(true)
    }
  }).catch(failed)

  return () => {
    active = false
    clearTimeout(timer)
  }
}

export function useRawPreview(projectId: string | null, photoId: string | null, enabled: boolean, sensorMask = false) {
  const [result, setResult] = useState<{ id: string; preview: Preview } | null>(null)
  const id = enabled && projectId && photoId ? `${projectId}:${photoId}` : null
  useEffect(() => {
    setResult(null)
    if (!id || !projectId || !photoId) return
    return requestRawPreview(projectId, photoId, (preview) => setResult({ id, preview }), sensorMask)
  }, [id, projectId, photoId, sensorMask])

  const current = id && result?.id === id ? result.preview : null
  return {
    aspect: current?.status === 'ready' ? current.aspect : null,
    checking: !!id && !current,
    url: current?.status === 'ready' ? current.url : null,
    loading: current?.status === 'loading',
    failed: current?.status === 'failed',
  }
}

/** Refuse to stretch a sensor mask over a differently cropped or rotated preview. */
export function matchingFrame(rawAspect: number | null, maskAspect: number | null): boolean {
  return !!rawAspect && !!maskAspect && Math.abs(rawAspect / maskAspect - 1) < 0.01
}
