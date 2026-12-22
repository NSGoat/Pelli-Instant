import { Skeleton } from '@heroui/react'
import { FolderX } from 'lucide-react'
import { lazy, Suspense, useEffect, useState } from 'react'
import { api } from '@/lib/api'
import { useT } from '@/lib/i18n'
import { useWindowFullscreen } from '@/hooks/use-window-fullscreen'
import { useWorkspaceKeyboard } from '@/hooks/use-workspace-keyboard'
import { useAppStore } from '@/store/app-store'
import { useReviewStore } from '@/store/review-store'
import { useWorkspaceStore } from '@/store/workspace-store'
import { EmptyGrid } from './EmptyGrid'
import { MarkFlash } from './MarkFlash'
import { PhotoGrid } from './PhotoGrid'
import { ReasonChips } from './ReasonChips'
import { TitleBar } from './TitleBar'

const Loupe = lazy(() => import('@/components/loupe/Loupe').then((m) => ({ default: m.Loupe })))
const CompareView = lazy(() => import('@/components/compare/CompareView').then((m) => ({ default: m.CompareView })))

function FolderWarning() {
  const t = useT()
  const project = useReviewStore((s) => s.project)
  const id = project?.id
  const [missing, setMissing] = useState<string | null>(null)

  useEffect(() => {
    if (!id) return
    let active = true
    let checking = false
    const check = async () => {
      if (checking || document.hidden) return
      checking = true
      try {
        const available = await api().projectFolderAvailable(id)
        if (active) setMissing(available ? null : id)
      } catch {
        // A transport error says nothing about the drive.
      } finally {
        checking = false
      }
    }
    void check()
    const timer = window.setInterval(check, 10_000)
    window.addEventListener('focus', check)
    document.addEventListener('visibilitychange', check)
    return () => {
      active = false
      window.clearInterval(timer)
      window.removeEventListener('focus', check)
      document.removeEventListener('visibilitychange', check)
    }
  }, [id])

  if (!project || missing !== id) return null
  return (
    <div role="status" className="flex items-center justify-center gap-2 bg-warning/10 px-4 py-2 text-xs text-warning" title={project.rootPath}>
      <FolderX className="size-4 shrink-0" aria-hidden />
      {t('review.folderUnavailable')}
    </div>
  )
}

function GridSkeleton() {
  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-3 p-5">
      {Array.from({ length: 18 }, (_, i) => (
        <Skeleton key={i} className="aspect-[4/3] rounded-xl" />
      ))}
    </div>
  )
}

function GridArea() {
  const loading = useAppStore((s) => s.loadingProject)
  const empty = useReviewStore((s) => s.visibleIds.length === 0)
  if (loading) return <GridSkeleton />
  if (empty) return <EmptyGrid />
  return <PhotoGrid />
}

/**
 * The review: one bar (decision tabs, search, sensitivity, export) and the
 * photos. Neutral grey around the photos so colours are judged without a cast.
 * Full screen (F) keeps the loupe's photo alone.
 */
export function Workspace() {
  useWorkspaceKeyboard()
  useWindowFullscreen()
  const mode = useWorkspaceStore((s) => s.mode)
  const fullscreen = useWorkspaceStore((s) => s.fullscreen)

  return (
    <div className="flex h-full flex-col bg-[#121212] animate-fade-in">
      {!fullscreen && <TitleBar />}
      {!fullscreen && <FolderWarning />}
      <main className="flex min-h-0 min-w-0 flex-1 flex-col">
        {mode === 'grid' ? (
          <>
            <ReasonChips />
            <div className="relative min-h-0 flex-1">
              <GridArea />
              <MarkFlash />
            </div>
          </>
        ) : (
          <Suspense fallback={<div className="flex-1 bg-[var(--loupe-bg)]" />}>{mode === 'loupe' ? <Loupe /> : <CompareView />}</Suspense>
        )}
      </main>
    </div>
  )
}
