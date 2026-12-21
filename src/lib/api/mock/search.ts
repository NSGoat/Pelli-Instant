import type { SearchHit } from '@/lib/contract'
import type { MockRecord } from './shoot'

/**
 * Fake CLIP text search: keyword matching on per-photo tags with synonyms in
 * several app languages, scored like a cosine similarity (≈ 0.15 … 0.35).
 */

const SYNONYMS: Record<string, string[]> = {
  mariee: ['bride', 'novia', 'braut', 'sposa', 'mariees', 'невеста', '新娘', '花嫁', '신부', 'brud', 'morsian', 'nevěsta', 'gelin', 'наречена'],
  marie: ['groom', 'novio', 'brautigam', 'sposo', 'жених', '新郎'],
  maries: ['couple', 'newlyweds', 'novios', 'brautpaar', 'sposi', 'pareja', 'coppia', 'paar'],
  bouquet: ['ramo', 'brautstrauss', 'strauss', 'mazzo', 'букет', 'букет невесты', '手捧花', '新娘手捧花', 'ブーケ', '花嫁 ブーケ', '부케', '신부 부케', '捧花', '新娘 捧花', 'bukett', 'brud bukett', 'buket', 'brud buket', 'kimppu', 'morsian kimppu', 'kytice', 'nevěsta kytice', 'buket', 'gelin buket', 'букет нареченої'],
  fleurs: ['flowers', 'flores', 'blumen', 'fiori', 'fleur', 'flower'],
  alliances: ['rings', 'ring', 'anillos', 'ringe', 'anelli', 'bagues', 'alliance'],
  gateau: ['cake', 'tarta', 'pastel', 'torte', 'kuchen', 'torta'],
  danse: ['dance', 'dancing', 'baile', 'tanz', 'ballo', 'danser', 'первый танец', 'танец', '第一支舞', '跳舞', 'ファーストダンス', '퍼스트 댄스', 'brudevals', 'häävalssi', 'první tanec', 'ilk dans', 'перший танець'],
  soiree: ['party', 'fiesta', 'feier', 'festa', 'fete'],
  ceremonie: ['ceremony', 'ceremonia', 'zeremonie', 'trauung', 'cerimonia'],
  'coucher de soleil': ['sunset', 'atardecer', 'sonnenuntergang', 'tramonto', 'golden hour', 'закат', 'семья на закате', '日落', '夕阳', '夕阳下的家人', '夕日と家族', '夕日', '노을 속 가족', '노을', '夕陽下的家人', '夕陽', 'familie i solnedgang', 'solnedgang', 'familie ved solnedgang', 'perhe auringonlaskussa', 'auringonlasku', 'rodina při západu slunce', 'západ slunce', 'gün batımında aile', 'gün batımı', 'родина на заході сонця', 'захід сонця'],
  champagne: ['champan', 'sekt', 'prosecco', 'toast', 'brindis'],
  enfant: ['child', 'kid', 'kids', 'children', 'nino', 'kind', 'bambino', 'enfants'],
  groupe: ['group', 'grupo', 'gruppe', 'gruppo', 'famille', 'family', 'familia', 'familie', 'famiglia', 'семья', 'групповое фото', '家人', '合影'],
  diner: ['dinner', 'cena', 'abendessen', 'repas', 'meal'],
  robe: ['dress', 'gown', 'vestido', 'kleid', 'abito', 'платье', 'белое платье', 'синее платье', '连衣裙', '白色连衣裙', '蓝色连衣裙', '白いドレス', '青いドレス', 'ドレス', '흰색 드레스', '파란 드레스', '드레스', '白色洋裝', '藍色洋裝', '洋裝', 'hvit kjole', 'blå kjole', 'kjole', 'hvid kjole', 'valkoinen mekko', 'sininen mekko', 'mekko', 'bílé šaty', 'modré šaty', 'šaty', 'beyaz elbise', 'mavi elbise', 'elbise', 'біла сукня', 'синя сукня', 'сукня'],
  costume: ['suit', 'traje', 'anzug', 'abito'],
  sourire: ['smile', 'smiling', 'sonrisa', 'lacheln', 'sorriso', 'rires', 'laugh', 'laughing'],
  portrait: ['retrato', 'portrat', 'ritratto'],
  preparatifs: ['getting ready', 'preparativos', 'vorbereitung', 'preparativi', 'preparation'],
  cocktail: ['vin d honneur', 'aperitif', 'aperitivo', 'empfang', 'reception'],
  voile: ['veil', 'velo', 'schleier'],
  chateau: ['castle', 'castillo', 'schloss', 'castello', 'domaine'],
  arche: ['arch', 'arco', 'bogen'],
  table: ['mesa', 'tisch', 'tavola', 'decoration', 'deco'],
}

export function normalise(text: string): string {
  return text
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .normalize('NFC')
    .replace(/[^\p{L}\p{N} ]+/gu, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

const CANONICAL = new Map<string, string>()
for (const [canonical, words] of Object.entries(SYNONYMS)) {
  CANONICAL.set(canonical, canonical)
  words.forEach((w) => CANONICAL.set(normalise(w), canonical))
}

/** Query → list of canonical concepts (multi-word synonyms first). */
export function concepts(query: string): string[] {
  let q = ` ${normalise(query)} `
  const found: string[] = []
  const phrases = [...CANONICAL.keys()].filter((k) => k.includes(' ')).sort((a, b) => b.length - a.length)
  for (const phrase of phrases) {
    if (q.includes(` ${phrase} `)) {
      found.push(CANONICAL.get(phrase) as string)
      q = q.replace(` ${phrase} `, ' ')
    }
  }
  for (const word of q.split(' ').filter((w) => w.length >= 3 || /[\p{sc=Han}\p{sc=Hangul}\p{sc=Hiragana}\p{sc=Katakana}]/u.test(w))) {
    found.push(CANONICAL.get(word) ?? word)
  }
  return [...new Set(found)]
}

export function searchRecords(records: MockRecord[], query: string): SearchHit[] {
  const wanted = concepts(query)
  if (!wanted.length) return []
  const hits: SearchHit[] = []
  for (const r of records) {
    const tags = r.tags.map(normalise)
    let matched = 0
    for (const c of wanted) {
      const hit = c.includes(' ')
        ? tags.some((t) => t === c || t.includes(c))
        : tags.some((t) => t === c || t.split(' ').includes(c))
      if (hit) matched += 1
    }
    if (!matched) continue
    const coverage = matched / wanted.length
    const jitter = ((r.index * 2654435761) % 1000) / 1000
    const score = 0.12 + coverage * 0.17 + r.m.aesthetic * 0.04 + jitter * 0.015
    hits.push({ photoId: r.id, score: Math.round(score * 1000) / 1000 })
  }
  const best = Math.max(0, ...hits.map((h) => h.score))
  return hits.filter((h) => h.score >= best - 0.065).sort((a, b) => b.score - a.score)
}
