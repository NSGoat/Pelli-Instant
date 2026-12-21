import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { formatAperture, formatFocal, formatShutter } from '../format'
import { CATALOGUES, detectLanguage, LANGUAGES, localeOf, translate } from './index'
import type { MessageTree } from './types'

function leaves(tree: MessageTree, prefix = ''): Map<string, string> {
  const out = new Map<string, string>()
  for (const [key, value] of Object.entries(tree)) {
    const path = prefix ? `${prefix}.${key}` : key
    if (typeof value === 'string') out.set(path, value)
    else if ('one' in value && 'other' in value && typeof value.other === 'string') {
      for (const [form, text] of Object.entries(value)) out.set(`${path}#${form}`, String(text))
    } else for (const [k, v] of leaves(value as MessageTree, path)) out.set(k, v)
  }
  return out
}

const messagePaths = (messages: Map<string, string>) => [...new Set([...messages.keys()].map((key) => key.split('#')[0]))].sort()

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()

describe('i18n', () => {
  const reference = leaves(CATALOGUES.fr as unknown as MessageTree)

  it.each(LANGUAGES)('%s has every message, none empty, with the same placeholders', (language) => {
    const messages = leaves(CATALOGUES[language] as unknown as MessageTree)
    expect(messagePaths(messages)).toEqual(messagePaths(reference))
    for (const [key, text] of reference) {
      const base = key.split('#')[0]
      const translated = messages.get(key) ?? messages.get(`${base}#other`)
      expect(translated, `${language}: ${key}`).toBeTruthy()
      if (!key.includes('#zero') && !key.includes('#one')) expect(placeholders(translated as string), `${language}: ${key}`).toEqual(placeholders(text))
    }
  })

  it('is a real translation, not a copy of English', () => {
    for (const language of ['es', 'de', 'it', 'pt', 'nl', 'pl', 'sv', 'zh', 'ru', 'ja', 'ko', 'zh-Hant', 'nb', 'da', 'fi', 'cs', 'tr', 'uk'] as const) {
      expect(translate(language, 'review.tabs.selected')).not.toBe(translate('en', 'review.tabs.selected'))
      expect(translate(language, 'plus.headline')).not.toBe(translate('en', 'plus.headline'))
    }
  })

  it('interpolates and pluralises with the locale rules', () => {
    expect(translate('fr', 'common.photos', { count: 1 })).toBe('1 photo')
    expect(translate('fr', 'common.photos', { count: 0 })).toBe('0 photo')
    expect(translate('fr', 'common.photos', { count: 1284 })).toBe('1 284 photos')
    expect(translate('en', 'common.photos', { count: 0 })).toBe('0 photos')
    expect(translate('de', 'common.photos', { count: 2 })).toMatch(/^2 /)
    expect(translate('en', 'marks.stars', { count: 0 })).toBe('No stars')
    expect(translate('fr', 'plus.settings.buy', { price: '25 €' })).toBe('Passer à Plus — 25 €')
    expect(translate('en', 'home.seeAll', { count: 1284 })).toBe('See all (1,284)')
  })

  it('uses the Polish few and many forms', () => {
    const photos = (count: number) => translate('pl', 'common.photos', { count })
    expect(photos(1)).toBe('1 zdjęcie')
    expect(photos(3)).toBe('3 zdjęcia')
    expect(photos(5)).toBe('5 zdjęć')
    expect(photos(22)).toBe('22 zdjęcia')
  })

  it('provides every Russian plural form and keeps its interpolation variables', () => {
    const russian = leaves(CATALOGUES.ru as unknown as MessageTree)
    const plurals = messagePaths(new Map([...reference].filter(([key]) => key.endsWith('#other'))))
    for (const path of plurals) {
      const other = placeholders(reference.get(`${path}#other`)!)
      const singular = placeholders(reference.get(`${path}#one`)!)
      for (const form of ['one', 'few', 'many', 'other']) {
        const key = `${path}#${form}`
        const text = russian.get(key)
        expect(text, key).toBeTruthy()
        if (form === 'one') {
          // Russian "one" also counts 21, 31…: it may leave out what only a
          // single item shows (a file name), never what every count shows.
          const found = placeholders(text!)
          expect(found, key).toEqual(expect.arrayContaining(other))
          expect([...new Set([...singular, ...other])], key).toEqual(expect.arrayContaining(found))
        } else {
          expect(placeholders(text!), key).toEqual(other)
        }
      }
    }
  })

  it('formats Russian counts, including teens, compounds and fractions', () => {
    const projects = (count: number) => translate('ru', 'home.allCount', { count })
    expect([0, 1, 2, 5, 11, 12, 14, 21, 24, 25, 1.5, 1284].map(projects)).toEqual([
      '0 проектов', '1 проект', '2 проекта', '5 проектов', '11 проектов', '12 проектов', '14 проектов',
      '21 проект', '24 проекта', '25 проектов', '1,5 проекта', '1 284 проекта',
    ])
    expect(translate('ru', 'marks.stars', { count: 0 })).toBe('Без звёзд')
    expect(translate('ru', 'export.cards.copy', { count: 21 })).toBe('Скопировать 21 отобранный кадр')
    expect(translate('ru', 'marks.othersRejected', { count: 21, name: 'IMG_1.CR3' })).toBe('Отбракован ещё 21 кадр')
    expect(localeOf('ru')).toBe('ru-RU')
  })

  it('formats Russian EXIF units and decimals', () => {
    expect(formatAperture(2.8, 'ru')).toBe('ƒ/2,8')
    expect(formatShutter('1/250', 'ru')).toBe('1/250 с')
    expect(formatShutter('0.5"', 'ru')).toBe('0,5 с')
    expect(formatFocal(105, 'ru')).toBe('105 мм')
    expect(formatShutter('1/250', 'en')).toBe('1/250 s')
  })

  it('speaks Japanese', () => {
    const photos = (count: number) => translate('ja', 'common.photos', { count })
    expect(photos(0)).toBe('0枚')
    expect(photos(1)).toBe('1枚')
    expect(photos(1284)).toBe('1,284枚')
    expect(formatShutter('1/250', 'ja')).toBe('1/250 秒')
    expect(formatShutter('0.5"', 'ja')).toBe('0.5 秒')
    expect(detectLanguage(['ja-JP', 'en-US'])).toBe('ja')
  })

  it('speaks Korean', () => {
    const photos = (count: number) => translate('ko', 'common.photos', { count })
    expect(photos(0)).toBe('사진 0장')
    expect(photos(1)).toBe('사진 1장')
    expect(photos(1284)).toBe('사진 1,284장')
    expect(formatShutter('1/250', 'ko')).toBe('1/250 초')
    expect(formatShutter('0.5"', 'ko')).toBe('0.5 초')
    expect(detectLanguage(['ko-KR'])).toBe('ko')
  })

  it('speaks Traditional Chinese', () => {
    const photos = (count: number) => translate('zh-Hant', 'common.photos', { count })
    expect(photos(0)).toBe('0 張照片')
    expect(photos(1)).toBe('1 張照片')
    expect(photos(1284)).toBe('1,284 張照片')
    expect(formatShutter('1/250', 'zh-Hant')).toBe('1/250 秒')
    expect(formatShutter('0.5"', 'zh-Hant')).toBe('0.5 秒')
    expect(detectLanguage(['zh-TW'])).toBe('zh-Hant')
    expect(detectLanguage(['zh-HK'])).toBe('zh-Hant')
    expect(detectLanguage(['zh-MO'])).toBe('zh-Hant')
    expect(detectLanguage(['zh-Hant'])).toBe('zh-Hant')
    expect(detectLanguage(['zh_Hant_HK'])).toBe('zh-Hant')
    expect(detectLanguage(['zh-Hant-CN'])).toBe('zh-Hant')
    expect(detectLanguage(['zh-Hans-HK'])).toBe('zh')
    expect(detectLanguage(['zh-SG'])).toBe('zh')
    expect(detectLanguage(['zh-CN', 'zh-TW'])).toBe('zh')
  })

  it('speaks Norwegian Bokmål', () => {
    const photos = (count: number) => translate('nb', 'common.photos', { count })
    expect(photos(0)).toBe('0 bilder')
    expect(photos(1)).toBe('1 bilde')
    expect(photos(1284)).toBe('1 284 bilder')
    expect(formatShutter('1/250', 'nb')).toBe('1/250 s')
    expect(formatShutter('0.5"', 'nb')).toBe('0,5 s')
    expect(detectLanguage(['nb-NO'])).toBe('nb')
    expect(detectLanguage(['no'])).toBe('nb')
    expect(detectLanguage(['no-NO'])).toBe('nb')
    expect(detectLanguage(['nn-NO'])).toBe('nb')
    expect(detectLanguage(['nn'])).toBe('nb')
  })

  it('speaks Danish', () => {
    const photos = (count: number) => translate('da', 'common.photos', { count })
    expect(photos(0)).toBe('0 billeder')
    expect(photos(1)).toBe('1 billede')
    expect(photos(1284)).toBe('1.284 billeder')
    expect(formatShutter('1/250', 'da')).toBe('1/250 s')
    expect(formatShutter('0.5"', 'da')).toBe('0,5 s')
    expect(detectLanguage(['da-DK'])).toBe('da')
  })

  it('speaks Finnish', () => {
    const photos = (count: number) => translate('fi', 'common.photos', { count })
    expect(photos(0)).toBe('0 kuvaa')
    expect(photos(1)).toBe('1 kuva')
    expect(photos(1284)).toBe('1 284 kuvaa')
    expect(formatShutter('1/250', 'fi')).toBe('1/250 s')
    expect(formatShutter('0.5"', 'fi')).toBe('0,5 s')
    expect(detectLanguage(['fi-FI'])).toBe('fi')
  })

  it('speaks Czech', () => {
    const photos = (count: number) => translate('cs', 'common.photos', { count })
    expect(photos(0)).toBe('0 fotek')
    expect(photos(1)).toBe('1 fotka')
    expect(photos(3)).toBe('3 fotky')
    expect(photos(5)).toBe('5 fotek')
    expect(photos(22)).toBe('22 fotek')
    expect(formatShutter('1/250', 'cs')).toBe('1/250 s')
    expect(formatShutter('0.5"', 'cs')).toBe('0,5 s')
    expect(detectLanguage(['cs-CZ'])).toBe('cs')
  })

  it('speaks Turkish', () => {
    const photos = (count: number) => translate('tr', 'common.photos', { count })
    expect(photos(0)).toBe('0 fotoğraf')
    expect(photos(1)).toBe('1 fotoğraf')
    expect(photos(1284)).toBe('1.284 fotoğraf')
    expect(formatShutter('1/250', 'tr')).toBe('1/250 sn')
    expect(formatShutter('0.5"', 'tr')).toBe('0,5 sn')
    expect(detectLanguage(['tr-TR'])).toBe('tr')
  })

  it('speaks Ukrainian', () => {
    const photos = (count: number) => translate('uk', 'common.photos', { count })
    expect(photos(0)).toBe('0 фото')
    expect(photos(1)).toBe('1 фото')
    expect(photos(1284)).toBe('1 284 фото')
    expect(formatShutter('1/250', 'uk')).toBe('1/250 с')
    expect(formatShutter('0.5"', 'uk')).toBe('0,5 с')
    expect(detectLanguage(['uk-UA', 'ru-RU'])).toBe('uk')
  })

  it('lists the same languages in the interface and the persisted engine settings', () => {
    const rust = readFileSync(new URL('../../../crates/cull-engine/src/settings.rs', import.meta.url), 'utf8')
    const languages = rust.match(/const LANGUAGES: .*?= &\[([^\]]+)\]/)?.[1]
    expect([...languages!.matchAll(/"([\w-]+)"/g)].map((match) => match[1])).toEqual(LANGUAGES)
  })

  it('picks the computer language the app speaks, else English', () => {
    expect(detectLanguage(['pl-PL', 'en-US'])).toBe('pl')
    expect(detectLanguage(['ru-RU', 'en-US'])).toBe('ru')
    expect(detectLanguage(['ru_RU'])).toBe('ru')
    expect(detectLanguage(['pt-BR'])).toBe('pt')
    expect(detectLanguage(['th-TH', 'sv-SE'])).toBe('sv')
    expect(detectLanguage(['zh-CN', 'en-US'])).toBe('zh')
    expect(detectLanguage(['zh-Hans'])).toBe('zh')
    expect(detectLanguage(['zh'])).toBe('zh')
    expect(detectLanguage(['th-TH'])).toBe('en')
    expect(detectLanguage([])).toBe('en')
  })
})
