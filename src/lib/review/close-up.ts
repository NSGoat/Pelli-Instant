import type { FaceView, NormRect } from '@/lib/contract'

/** What the loupe's close-up shows of the face: the eyes (focus), the face (expression), the whole head (who it is). */
export type Framing = 'eyes' | 'face' | 'head'
export const FRAMINGS: Framing[] = ['eyes', 'face', 'head']

export function nextFraming(framing: Framing): Framing {
  return FRAMINGS[(FRAMINGS.indexOf(framing) + 1) % FRAMINGS.length]
}

/** Index of the main face of a photo: large and sharp first; -1 without faces. */
export function mainFace(faces: FaceView[]): number {
  const weight = (f: FaceView) => (f.sharpness ?? 0) * f.bbox.h
  let main = -1
  faces.forEach((f, i) => {
    const best = faces[main]
    if (!best || weight(f) > weight(best) || (weight(f) === weight(best) && f.bbox.h > best.bbox.h)) main = i
  })
  return main
}

/**
 * Square region of the picture, in normalised image coordinates, kept inside
 * it. `side` is in image heights, like every length here: one unit is as
 * long across the picture as down it.
 */
function squareRegion(cx: number, cy: number, side: number, aspect: number): NormRect {
  const s = Math.min(side, aspect, 1)
  const w = s / aspect
  return { x: Math.min(1 - w, Math.max(0, cx - w / 2)), y: Math.min(1 - s, Math.max(0, cy - s / 2)), w, h: s }
}

/** Square crop region around a face. */
export function faceRegion(bbox: NormRect, aspect: number, padding = 1.8): NormRect {
  return squareRegion(bbox.x + bbox.w / 2, bbox.y + bbox.h / 2, Math.max(bbox.w * aspect, bbox.h) * padding, aspect)
}

/**
 * Region of the close-up for a framing. `minSide` (in image heights) stops
 * the enlargement on a small face: past a few screen pixels per photo pixel,
 * any eye looks soft.
 */
export function closeUpRegion(face: FaceView, framing: Framing, aspect: number, minSide = 0): NormRect {
  const { bbox } = face
  const faceSide = Math.max(bbox.w * aspect, bbox.h)
  if (framing !== 'eyes') return faceRegion(bbox, aspect, Math.max(framing === 'head' ? 2 : 1.1, minSide / faceSide))
  const [right, left] = face.eyes
  const x = (right.x + left.x) / 2
  const y = (right.y + left.y) / 2
  // Eyes the detector could not place: their usual height in the face.
  const placed = x > bbox.x && x < bbox.x + bbox.w && y > bbox.y && y < bbox.y + bbox.h
  const cx = placed ? x : bbox.x + bbox.w / 2
  const cy = placed ? y : bbox.y + bbox.h * 0.4
  // A face in profile has its eyes nearly on top of each other: the face's width then leads.
  const gap = placed ? Math.hypot((right.x - left.x) * aspect, right.y - left.y) : 0
  return squareRegion(cx, cy, Math.max(gap * 1.6, bbox.w * aspect * 0.55, minSide), aspect)
}

/** Smaller than this, the close-up tells no more than the thumbnails of the inspector. */
export const CLOSE_UP_MIN = 260
export const CLOSE_UP_MAX = 640
/** Height of the close-up's controls, under its picture. */
export const CLOSE_UP_CONTROLS = 44

/**
 * Side of the close-up in the space the fitted photo leaves beside it, the
 * photo keeping its size; 0 when there is not enough room (a landscape photo
 * across the whole loupe, a small window).
 */
export function closeUpSide(stage: { width: number; height: number }, photoWidth: number, padding: number, band: number): number {
  const across = stage.width - photoWidth - padding * 3
  const down = stage.height - band - padding * 2 - CLOSE_UP_CONTROLS
  const side = Math.floor(Math.min(across, down, CLOSE_UP_MAX))
  return side >= CLOSE_UP_MIN ? side : 0
}
