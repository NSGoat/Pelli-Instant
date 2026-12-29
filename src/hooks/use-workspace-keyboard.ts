import { useEffect } from 'react'
import type { PhotoView } from '@/lib/contract'
import { supportsRawPreview } from './use-raw-preview'
import { isTypingTarget, leftToControl, resolveShortcut, type KeyTarget, type ShortcutAction } from '@/lib/review/keyboard'
import { mainFace, nextFraming } from '@/lib/review/close-up'
import { useAppStore } from '@/store/app-store'
import { usePrefsStore } from '@/store/prefs-store'
import { useReviewStore } from '@/store/review-store'
import { COMPARE_PAGE_SIZE, useWorkspaceStore } from '@/store/workspace-store'

/** Ids compared with C: the multi-selection, else the focused group, else focus + next. */
export function compareCandidates(): string[] {
  const review = useReviewStore.getState()
  const selected = Object.keys(review.selection)
  if (selected.length >= 2) return review.visibleIds.filter((id) => review.selection[id])
  const focus = review.focusId
  if (!focus) return []
  const gid = review.photos[focus]?.assessment?.groupId
  if (gid !== null && gid !== undefined && review.groups[gid]) return review.groups[gid].photoIds
  const index = review.visibleIds.indexOf(focus)
  return review.visibleIds.slice(index, index + 2)
}

/** Zoom target of the loupe: the sharpest face, else the centre. */
export function zoomTarget(photoId: string | null): { x: number; y: number } {
  const photo = photoId ? useReviewStore.getState().photos[photoId] : undefined
  const face = photo?.faces[mainFace(photo.faces)]
  return face ? { x: face.bbox.x + face.bbox.w / 2, y: face.bbox.y + face.bbox.h * 0.45 } : { x: 0.5, y: 0.5 }
}

/**
 * Choose (1–4) in the compare view, the same rule as S: keeps that photo,
 * rejects the others shown on this page and the other selected photos of the
 * comparison; to-review photos of other pages, never seen, don't move.
 */
export function pickCompareWinner(index: number): void {
  const ws = useWorkspaceStore.getState()
  const page = ws.compareIds.slice(ws.comparePage * COMPARE_PAGE_SIZE, ws.comparePage * COMPARE_PAGE_SIZE + COMPARE_PAGE_SIZE)
  const winner = page[index]
  if (!winner) return
  void useReviewStore.getState().choose({ id: winner, seen: page, pool: ws.compareIds, advance: false })
  ws.closeOverlay()
}

/** Face shown in the loupe's close-up: the one picked on this photo, else the main one; -1 without faces. */
export function closeUpFaceIndex(photo: PhotoView, picked: { photoId: string; index: number } | null): number {
  return picked?.photoId === photo.id && picked.index < photo.faces.length ? picked.index : mainFace(photo.faces)
}

/** The close-up's next face, in the order of the inspector's thumbnails. */
export function showNextFace(photo: PhotoView): void {
  const ws = useWorkspaceStore.getState()
  if (photo.faces.length > 1) ws.setCloseUpFace(photo.id, (closeUpFaceIndex(photo, ws.closeUpFace) + 1) % photo.faces.length)
}

function run(action: ShortcutAction): void {
  const review = useReviewStore.getState()
  const ws = useWorkspaceStore.getState()
  const app = useAppStore.getState()
  switch (action.type) {
    case 'move':
      review.move(action.dir)
      if (ws.mode === 'loupe') ws.resetZoom()
      break
    case 'groupMove':
      review.moveInGroup(action.delta)
      if (ws.mode === 'loupe') ws.resetZoom()
      break
    case 'flag':
      void review.mark({ flag: action.flag })
      break
    case 'choose':
      void review.choose()
      break
    case 'fullscreen':
      if (ws.mode === 'grid' && !review.focusId) break
      ws.toggleFullscreen()
      break
    case 'rating':
      void review.mark({ rating: action.rating })
      break
    case 'label':
      void review.mark({ label: action.label })
      break
    case 'loupe':
      if (review.focusId) ws.toggleLoupe()
      break
    case 'escape':
      // Full screen first; Esc again leaves the loupe.
      if (ws.fullscreen) ws.exitFullscreen()
      else if (ws.mode !== 'grid') ws.closeOverlay()
      else if (review.selectionCount) review.clearSelection()
      else if (review.search.hits) review.clearSearch()
      break
    case 'compare': {
      const ids = compareCandidates()
      if (ids.length >= 2) ws.openCompare(ids)
      break
    }
    case 'group': {
      const gid = review.focusId ? review.photos[review.focusId]?.assessment?.groupId : null
      if (gid !== null && gid !== undefined) {
        if (!review.filters.stackGroups) review.setStackGroups(true)
        review.toggleGroup(gid)
      }
      break
    }
    case 'selectAll':
      review.selectAllVisible()
      break
    case 'search':
      ws.requestSearchFocus()
      break
    case 'export':
      app.openDialog('export')
      break
    case 'toggleClipping':
      ws.toggleClipping()
      break
    case 'toggleRaw':
      ws.toggleRawPreview()
      break
    case 'zoom':
      if (ws.mode === 'grid') {
        if (!review.focusId) break
        ws.openLoupe()
      }
      ws.setZoom(useWorkspaceStore.getState().zoom.active ? { active: false } : { active: true, ...zoomTarget(review.focusId) })
      break
    case 'advisor':
      usePrefsStore.getState().showAdvisor()
      break
    // Without a face, or the room for it, the close-up is not there to change.
    case 'closeUp': {
      if (!ws.closeUpFits) break
      const prefs = usePrefsStore.getState()
      if (prefs.closeUpOpen) prefs.setCloseUpFraming(nextFraming(prefs.closeUpFraming))
      else prefs.toggleCloseUp()
      break
    }
    case 'closeUpFace': {
      const photo = review.focusId ? review.photos[review.focusId] : undefined
      if (photo && ws.closeUpFits && usePrefsStore.getState().closeUpOpen) showNextFace(photo)
      break
    }
    case 'undo':
      void review.undo()
      break
    case 'help':
      app.openDialog('shortcuts')
      break
    case 'winner':
      pickCompareWinner(action.index)
      break
    case 'page':
      ws.setComparePage(ws.comparePage + action.delta)
      break
  }
}

/** Global keyboard of the review workspace (Lightroom/Photo Mechanic keys). */
export function useWorkspaceKeyboard(): void {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.isComposing) return
      const app = useAppStore.getState()
      if ((e.metaKey || e.ctrlKey) && (e.key === ',' || (e.code === 'Comma' && /^[бБ]$/.test(e.key)))) {
        e.preventDefault()
        app.openDialog('settings')
        return
      }
      if (app.dialog || app.openError || app.screen !== 'workspace') return
      // ⌘+ / ⌘− : bigger or smaller thumbnails (the grid has no slider).
      if ((e.metaKey || e.ctrlKey) && !e.altKey && ['=', '+', '-'].includes(e.key) && useWorkspaceStore.getState().mode === 'grid') {
        e.preventDefault()
        const prefs = usePrefsStore.getState()
        prefs.setThumbSize(prefs.thumbSize + (e.key === '-' ? -40 : 40))
        return
      }
      if (isTypingTarget(e.target) || leftToControl(e.key, e.target as KeyTarget | null)) return
      if (document.querySelector('[data-slot="base"][role="dialog"], [role="menu"]')) return
      const action = resolveShortcut(e, useWorkspaceStore.getState().mode)
      if (!action) return
      if (action.type === 'toggleClipping' && e.repeat) return
      if (action.type === 'toggleRaw') {
        const { photos, focusId } = useReviewStore.getState()
        if (e.repeat || !focusId || photos[focusId]?.kind !== 'raw' || !supportsRawPreview()) return
      }
      e.preventDefault()
      run(action)
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [])
}
