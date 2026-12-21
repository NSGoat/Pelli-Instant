import { EyeOff, ScanFace, X } from 'lucide-react'
import { useState } from 'react'
import { SegmentedControl } from '@/components/ui/SegmentedControl'
import { showNextFace } from '@/hooks/use-workspace-keyboard'
import type { NormRect, PhotoView } from '@/lib/contract'
import { formatNumber } from '@/lib/format'
import { useT } from '@/lib/i18n'
import { CLOSE_UP_CONTROLS, closeUpRegion, FRAMINGS } from '@/lib/review/close-up'
import { usePrefsStore } from '@/store/prefs-store'

/** Screen pixels per photo pixel, at most: more would make a sharp eye look soft. */
const MAX_ENLARGEMENT = 4

/** One file of the photo, placed so that `region` fills the square. */
function Crop({ src, region, onSize }: { src: string; region: NormRect; onSize?: (height: number) => void }) {
  return (
    <img
      src={src}
      alt=""
      draggable={false}
      onLoad={onSize && ((e) => onSize(e.currentTarget.naturalHeight))}
      className="absolute max-w-none select-none"
      style={{
        width: `${100 / region.w}%`,
        height: `${100 / region.h}%`,
        left: `${(-region.x / region.w) * 100}%`,
        top: `${(-region.y / region.h) * 100}%`,
      }}
    />
  )
}

/**
 * Large close-up of a face, in the space the photo leaves beside it: the
 * focus on the eyes and the expression are judged without zooming. The
 * framing stays from one photo to the next.
 */
export function CloseUpPanel({
  photo,
  faceIndex,
  previewUrl,
  aspect,
  side,
  left,
  top,
  onZoom,
}: {
  photo: PhotoView
  faceIndex: number
  previewUrl: string | null
  aspect: number
  side: number
  left: number
  top: number
  /** click on the picture: the photo at 100 % on this face */
  onZoom: () => void
}) {
  const t = useT()
  const framing = usePrefsStore((s) => s.closeUpFraming)
  const setFraming = usePrefsStore((s) => s.setCloseUpFraming)
  const toggle = usePrefsStore((s) => s.toggleCloseUp)
  // Real height of the preview: the one a camera embeds in a RAW can be small.
  const [loaded, setLoaded] = useState<{ src: string; height: number } | null>(null)
  const height = (loaded?.src === previewUrl ? loaded?.height : null) ?? photo.height
  const face = photo.faces[faceIndex]
  if (!face) return null
  const region = closeUpRegion(face, framing, aspect, height ? side / (height * MAX_ENLARGEMENT) : 0)
  const closed = face.eyesClosed === true

  return (
    <section aria-label={t('loupe.closeUp.title')} className="absolute z-10 animate-fade-in" style={{ left, top, width: side }}>
      <button
        type="button"
        onClick={onZoom}
        aria-label={`${t('inspector.face', { n: formatNumber(faceIndex + 1) })} · ${t(`loupe.closeUp.${framing}`)}`}
        className="focus-ring photo-well relative block cursor-zoom-in overflow-hidden rounded-2xl shadow-[0_12px_40px_rgba(0,0,0,0.25)] ring-1 ring-white/10"
        style={{ width: side, height: side }}
      >
        {/* The thumbnail holds the place until the large preview is there. */}
        {photo.thumbUrl && <Crop src={photo.thumbUrl} region={region} />}
        {previewUrl && <Crop key={previewUrl} src={previewUrl} region={region} onSize={(h) => setLoaded({ src: previewUrl, height: h })} />}
        {closed && (
          <span className="absolute bottom-3 left-3 inline-flex h-6 items-center gap-1 rounded-full bg-black/55 px-2.5 text-[11px] font-semibold text-white/90 backdrop-blur-md">
            <EyeOff className="size-3" aria-hidden />
            {t('inspector.eyesClosed')}
          </span>
        )}
      </button>
      <div className="flex items-end justify-between gap-2" style={{ height: CLOSE_UP_CONTROLS }}>
        <SegmentedControl
          size="sm"
          value={framing}
          onChange={setFraming}
          focusOnClick={false}
          label={t('loupe.closeUp.framing')}
          options={FRAMINGS.map((value) => ({ value, label: t(`loupe.closeUp.${value}`), title: `${t(`loupe.closeUp.${value}`)} (V)` }))}
        />
        <div className="flex items-center gap-1">
          {photo.faces.length > 1 && (
            <button
              type="button"
              aria-label={t('loupe.closeUp.nextFace')}
              title={`${t('loupe.closeUp.nextFace')} (⇧V)`}
              onClick={() => showNextFace(photo)}
              className="focus-ring tabular inline-flex h-8 items-center gap-1.5 rounded-full px-2.5 text-xs font-medium text-white/60 transition-colors hover:bg-white/10 hover:text-white"
            >
              <ScanFace className="size-3.5" aria-hidden />
              {formatNumber(faceIndex + 1)}/{formatNumber(photo.faces.length)}
            </button>
          )}
          <button
            type="button"
            aria-label={t('loupe.closeUp.hide')}
            title={t('loupe.closeUp.hide')}
            onClick={toggle}
            className="focus-ring flex size-8 items-center justify-center rounded-full text-white/60 transition-colors hover:bg-white/10 hover:text-white"
          >
            <X className="size-4" />
          </button>
        </div>
      </div>
    </section>
  )
}
