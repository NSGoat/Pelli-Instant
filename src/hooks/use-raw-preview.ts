import { useEffect, useState } from 'react'
import { api, currentTransport } from '@/lib/api'
import { isMac } from '@/lib/platform'

export function supportsRawPreview(): boolean {
  return isMac() && currentTransport() !== 'mock'
}

type Preview = { status: 'loading' | 'failed' } | { status: 'ready'; url: string }

// Only new renders wait for navigation to settle. Cache reads must never
// queue behind a previous frame's Core Image render.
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

  void api().largePreview(projectId, photoId, 'cached').then((url) => {
    if (!active) return
    if (url) return display(url)
    show({ status: 'loading' })
    timer = setTimeout(() => {
      pending = pending.then(async () => {
        if (active) await display(await api().largePreview(projectId, photoId, true))
      }).catch(failed)
    }, 100)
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
