import { describe, expect, it } from 'vitest'
import type { FaceView } from '@/lib/contract'
import { CLOSE_UP_MAX, closeUpRegion, closeUpSide, mainFace, nextFraming } from './close-up'

const face = (x: number, y: number, h: number, options: Partial<FaceView> = {}): FaceView => {
  const w = (h * 0.76) / (2 / 3)
  return {
    bbox: { x: x - w / 2, y: y - h / 2, w, h },
    eyes: [
      { x: x - w * 0.2, y: y - h * 0.1 },
      { x: x + w * 0.2, y: y - h * 0.1 },
    ],
    confidence: 0.9,
    rightEyeOpen: 1,
    leftEyeOpen: 1,
    eyesClosed: false,
    sharpness: 0.8,
    ...options,
  }
}
/** portrait, 2:3 */
const ASPECT = 2 / 3

describe('close-up of a face', () => {
  it('picks the large and sharp face first', () => {
    expect(mainFace([])).toBe(-1)
    expect(mainFace([face(0.2, 0.5, 0.1), face(0.5, 0.5, 0.3), face(0.8, 0.5, 0.2)])).toBe(1)
    // A large blurred face in the foreground is not the subject.
    expect(mainFace([face(0.2, 0.5, 0.3, { sharpness: 0.1 }), face(0.6, 0.5, 0.2)])).toBe(1)
    // Focus unknown: the largest.
    expect(mainFace([face(0.2, 0.5, 0.1, { sharpness: null }), face(0.5, 0.5, 0.3, { sharpness: null })])).toBe(1)
  })

  it('goes round the framings', () => {
    expect(nextFraming('eyes')).toBe('face')
    expect(nextFraming('face')).toBe('head')
    expect(nextFraming('head')).toBe('eyes')
  })

  it('widens from the eyes to the face to the head', () => {
    const f = face(0.5, 0.5, 0.2)
    const [eyes, whole, head] = (['eyes', 'face', 'head'] as const).map((framing) => closeUpRegion(f, framing, ASPECT))
    expect(eyes.h).toBeLessThan(whole.h)
    expect(whole.h).toBeLessThan(head.h)
    // The eyes are in the middle of their framing, the whole face is in its own.
    expect(eyes.y + eyes.h / 2).toBeCloseTo(0.48)
    expect(whole.y).toBeLessThan(f.bbox.y)
    expect(whole.y + whole.h).toBeGreaterThan(f.bbox.y + f.bbox.h)
  })

  it('stays square and inside the photo', () => {
    for (const f of [face(0.5, 0.5, 0.2), face(0.05, 0.04, 0.2), face(0.97, 0.98, 0.3), face(0.5, 0.4, 0.8)]) {
      for (const framing of ['eyes', 'face', 'head'] as const) {
        const r = closeUpRegion(f, framing, ASPECT)
        expect(r.w * ASPECT).toBeCloseTo(r.h)
        expect(Math.min(r.x, r.y)).toBeGreaterThanOrEqual(0)
        expect(Math.max(r.x + r.w, r.y + r.h)).toBeLessThanOrEqual(1 + 1e-9)
      }
    }
  })

  it('frames the eyes of a face in profile, or eyes that were not placed', () => {
    const profile = face(0.5, 0.5, 0.2, { eyes: [{ x: 0.45, y: 0.47 }, { x: 0.45, y: 0.47 }] })
    expect(closeUpRegion(profile, 'eyes', ASPECT).h).toBeCloseTo(0.2 * 0.76 * 0.55)
    const unplaced = closeUpRegion(face(0.5, 0.5, 0.2, { eyes: [{ x: 0, y: 0 }, { x: 0, y: 0 }] }), 'eyes', ASPECT)
    expect(unplaced.x + unplaced.w / 2).toBeCloseTo(0.5)
    expect(unplaced.y + unplaced.h / 2).toBeCloseTo(0.48)
  })

  it('does not enlarge a small face beyond the limit', () => {
    for (const framing of ['eyes', 'face', 'head'] as const) expect(closeUpRegion(face(0.5, 0.5, 0.02), framing, ASPECT, 0.1).h).toBeCloseTo(0.1)
  })

  it('takes the room the photo leaves, or none', () => {
    // A portrait photo, 453 px wide in a 1100 × 760 loupe.
    expect(closeUpSide({ width: 1100, height: 760 }, 453, 20, 60)).toBe(587)
    expect(closeUpSide({ width: 2400, height: 1400 }, 840, 20, 60)).toBe(CLOSE_UP_MAX)
    // A landscape photo across the loupe, a small window, a loupe not measured yet.
    expect(closeUpSide({ width: 1100, height: 760 }, 990, 20, 60)).toBe(0)
    expect(closeUpSide({ width: 700, height: 500 }, 260, 20, 60)).toBe(356)
    expect(closeUpSide({ width: 560, height: 500 }, 260, 20, 60)).toBe(0)
    expect(closeUpSide({ width: 0, height: 0 }, 0, 20, 60)).toBe(0)
  })
})
