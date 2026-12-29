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

export function pickCompareWinner(index: number): void {
  const ws = useWorkspaceStore.getState()
  const page = ws.compareIds.slice(ws.comparePage * COMPARE_PAGE_SIZE, ws.comparePage * COMPARE_PAGE_SIZE + COMPARE_PAGE_SIZE)
  const winner = page[index]
  if (!winner) return
  void useReviewStore.getState().choose({ id: winner, seen: page, pool: ws.compareIds, advance: false })
  ws.closeOverlay()
}

export function toggleCompareKeep(index: number): void {
  const ws = useWorkspaceStore.getState()
  const id = ws.compareIds[ws.comparePage * COMPARE_PAGE_SIZE + index]
  const review = useReviewStore.getState()
  const photo = id ? review.photos[id] : undefined
  if (photo) void review.mark({ flag: photo.mark.flag === 'pick' ? 'none' : 'pick' }, { ids: [id], advance: false })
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
    const held = new Map<string, { index: number; id: string; marked: boolean }>()
    const numberKey = (e: KeyboardEvent) => /^(?:Digit|Numpad)([1-4])$/.exec(e.code)?.[1] ?? (/^[1-4]$/.test(e.key) ? e.key : null)
    const comparedId = (index: number) => {
      const ws = useWorkspaceStore.getState()
      return ws.mode === 'compare' ? ws.compareIds[ws.comparePage * COMPARE_PAGE_SIZE + index] : undefined
    }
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
      const ws = useWorkspaceStore.getState()
      if (ws.mode === 'compare' && !e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey) {
        const digit = numberKey(e)
        if (digit) {
          const index = Number(digit) - 1
          const id = comparedId(index)
          if (id) {
            e.preventDefault()
            const key = e.code || digit
            if (!e.repeat && !held.has(key)) {
              for (const previous of held.values()) previous.marked = true
              held.set(key, { index, id, marked: held.size > 0 })
            }
            return
          }
        }
        if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
          const current = [...held.values()].at(-1)
          if (current && comparedId(current.index) === current.id) {
            e.preventDefault()
            current.marked = true
            if (!e.repeat) void useReviewStore.getState().mark({ flag: e.key === 'ArrowUp' ? 'pick' : 'reject' }, { ids: [current.id], advance: false })
            return
          }
        }
      }
      const action = resolveShortcut(e, ws.mode)
      if (!action) return
      if (action.type === 'toggleRaw') {
        const { photos, focusId } = useReviewStore.getState()
        if (e.repeat || !focusId || photos[focusId]?.kind !== 'raw' || !supportsRawPreview()) return
      }
      e.preventDefault()
      run(action)
    }
    const onKeyUp = (e: KeyboardEvent) => {
      const digit = numberKey(e)
      if (!digit) return
      const key = e.code || digit
      const current = held.get(key)
      if (!current) return
      held.delete(key)
      const app = useAppStore.getState()
      if (!current.marked && !app.dialog && !app.openError && app.screen === 'workspace' && comparedId(current.index) === current.id && !document.querySelector('[data-slot="base"][role="dialog"], [role="menu"]')) {
        pickCompareWinner(current.index)
      }
    }
    const cancelHeld = () => held.clear()
    window.addEventListener('keydown', onKeyDown)
    window.addEventListener('keyup', onKeyUp)
    window.addEventListener('blur', cancelHeld)
    return () => {
      window.removeEventListener('keydown', onKeyDown)
      window.removeEventListener('keyup', onKeyUp)
      window.removeEventListener('blur', cancelHeld)
    }
  }, [])
}
