import { useLayoutEffect, useState, type RefObject } from 'react'

/**
 * Content-box size of an element, kept up to date with a ResizeObserver. An
 * element that comes and goes is given itself (kept in a state by a callback
 * ref), not through a ref object.
 */
export function useElementSize(target: RefObject<HTMLElement | null> | HTMLElement | null): { width: number; height: number } {
  const [size, setSize] = useState({ width: 0, height: 0 })
  useLayoutEffect(() => {
    const el = target && 'current' in target ? target.current : target
    if (!el) return
    const update = () => setSize((prev) => (prev.width === el.clientWidth && prev.height === el.clientHeight ? prev : { width: el.clientWidth, height: el.clientHeight }))
    update()
    const observer = new ResizeObserver(update)
    observer.observe(el)
    return () => observer.disconnect()
  }, [target])
  return size
}
