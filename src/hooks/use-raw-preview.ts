import { useEffect, useState } from 'react'
import { api, currentTransport } from '@/lib/api'
import { isMac } from '@/lib/platform'

export function supportsRawPreview(): boolean {
  return isMac() && currentTransport() !== 'mock'
}

type Render = { id: string; url: string | null }

// Render only the visible photo. Wait out fast keyboard navigation and
// serialise decodes so stale frames never queue a shoot's worth of RAWs.
let pending = Promise.resolve()

export function useRawPreview(projectId: string | null, photoId: string | null, enabled: boolean) {
  const [result, setResult] = useState<Render | null>(null)
  const id = enabled && projectId && photoId ? `${projectId}:${photoId}` : null

  useEffect(() => {
    setResult(null)
    if (!id || !projectId || !photoId) return
    let active = true
    const timer = window.setTimeout(() => {
      pending = pending.then(async () => {
        if (!active) return
        try {
          const url = await api().largePreview(projectId, photoId, true)
          if (!active) return
          if (!url) throw new Error('No RAW preview')
          // Keep the JPEG visible until the webview can actually display the RAW.
          const image = new Image()
          image.src = url
          await image.decode()
          if (active) setResult({ id, url })
        } catch {
          if (active) setResult({ id, url: null })
        }
      })
    }, 100)
    return () => {
      active = false
      window.clearTimeout(timer)
    }
  }, [id, projectId, photoId])

  const current = id && result?.id === id ? result : null
  return { url: current?.url ?? null, loading: !!id && !current, failed: !!current && !current.url }
}
