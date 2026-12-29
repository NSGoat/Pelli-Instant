import { beforeEach, describe, expect, it } from 'vitest'
import { useWorkspaceStore } from './workspace-store'

describe('workspace store', () => {
  beforeEach(() => useWorkspaceStore.getState().reset())

  it('keeps the zoom point when switching previews and resets the mode on leaving Loupe', () => {
    const ws = useWorkspaceStore.getState()
    ws.openLoupe()
    const zoom = { active: true, x: 0.25, y: 0.6 }
    ws.toggleClipping()
    ws.setZoom(zoom)
    ws.toggleRawPreview()
    expect(useWorkspaceStore.getState()).toMatchObject({ clipping: true, rawPreview: true, zoom })
    ws.toggleRawPreview()
    expect(useWorkspaceStore.getState()).toMatchObject({ clipping: true, rawPreview: false, zoom })
    ws.toggleRawPreview()
    ws.openCompare(['a', 'b'])
    ws.closeOverlay()
    expect(useWorkspaceStore.getState().rawPreview).toBe(true)
    ws.closeOverlay()
    expect(useWorkspaceStore.getState().rawPreview).toBe(false)
  })

  it('closes the compare view back to the loupe it was opened from', () => {
    const ws = useWorkspaceStore.getState()
    ws.openLoupe()
    ws.openCompare(['a', 'b'])
    expect(useWorkspaceStore.getState().mode).toBe('compare')
    useWorkspaceStore.getState().closeOverlay()
    expect(useWorkspaceStore.getState().mode).toBe('loupe')
    // Then the loupe closes to the grid, as always.
    useWorkspaceStore.getState().closeOverlay()
    expect(useWorkspaceStore.getState().mode).toBe('grid')
  })

  it('closes the compare view opened from the grid back to the grid', () => {
    useWorkspaceStore.getState().openCompare(['a', 'b', 'c'])
    useWorkspaceStore.getState().closeOverlay()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'grid', compareIds: [] })
  })

  it('remembers the origin when another comparison opens from the compare view', () => {
    useWorkspaceStore.getState().openLoupe()
    useWorkspaceStore.getState().openCompare(['a', 'b'])
    useWorkspaceStore.getState().openCompare(['c', 'd'])
    useWorkspaceStore.getState().closeOverlay()
    expect(useWorkspaceStore.getState().mode).toBe('loupe')
  })

  it('enters full screen from the loupe, or from the grid by opening the loupe', () => {
    useWorkspaceStore.getState().toggleFullscreen()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'loupe', fullscreen: true })
    useWorkspaceStore.getState().toggleFullscreen()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'loupe', fullscreen: false })
    useWorkspaceStore.getState().toggleFullscreen()
    expect(useWorkspaceStore.getState().fullscreen).toBe(true)
  })

  it('leaves full screen first (Esc, the window’s green button), the loupe stays', () => {
    useWorkspaceStore.getState().toggleFullscreen()
    useWorkspaceStore.getState().exitFullscreen()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'loupe', fullscreen: false })
    useWorkspaceStore.getState().exitFullscreen()
    expect(useWorkspaceStore.getState().mode).toBe('loupe')
  })

  it('is full screen only in the loupe: leaving it or comparing ends it', () => {
    useWorkspaceStore.getState().toggleFullscreen()
    useWorkspaceStore.getState().openCompare(['a', 'b'])
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'compare', fullscreen: false })
    useWorkspaceStore.getState().closeOverlay()
    useWorkspaceStore.getState().toggleFullscreen()
    useWorkspaceStore.getState().closeOverlay()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'grid', fullscreen: false })
    // Not from the compare view.
    useWorkspaceStore.getState().openCompare(['a', 'b'])
    useWorkspaceStore.getState().toggleFullscreen()
    expect(useWorkspaceStore.getState()).toMatchObject({ mode: 'compare', fullscreen: false })
  })
})
