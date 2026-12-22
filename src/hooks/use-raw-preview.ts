import { useEffect, useState } from 'react'
import { api, currentTransport } from '@/lib/api'
import { isMac } from '@/lib/platform'

export function supportsRawPreview(): boolean {
  return isMac() && currentTransport() !== 'mock'
}

type Preview = { status: 'loading' | 'failed' } | { status: 'ready'; url: string }

let pending = Promise.resolve()

export function requestRawPreview(projectId: string, photoId: string, show: (preview: Preview) => void) {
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
    if (active) show({ status: 'ready', url })
  }

  const render = (refresh: boolean) => {
    show({ status: 'loading' })
    timer = setTimeout(() => {
      pending = pending.then(async () => {
        if (!active) return
        const url = await api().largePreview(projectId, photoId, refresh ? 'refresh' : true)
        await display(refresh && url ? `${url}${url.includes('?') ? '&' : '?'}rawRefresh=${Date.now()}` : url)
      }).catch(failed)
    }, 100)
  }

  void api().largePreview(projectId, photoId, 'cached').then(async (url) => {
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

export function useRawPreview(projectId: string | null, photoId: string | null, enabled: boolean) {
  const [result, setResult] = useState<{ id: string; preview: Preview } | null>(null)
  const id = enabled && projectId && photoId ? `${projectId}:${photoId}` : null
  useEffect(() => {
    setResult(null)
    if (!id || !projectId || !photoId) return
    return requestRawPreview(projectId, photoId, (preview) => setResult({ id, preview }))
  }, [id, projectId, photoId])

  const current = id && result?.id === id ? result.preview : null
  return {
    checking: !!id && !current,
    url: current?.status === 'ready' ? current.url : null,
    loading: current?.status === 'loading',
    failed: current?.status === 'failed',
  }
}
