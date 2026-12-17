/** Termes du Glossaire (M9-7), dans l'ordre d'affichage, par categorie.
 * Nom et definition vivent dans `locales/<langue>/glossary.json`
 * (`terms.<id>.name`, `terms.<id>.definition`). */
export const GLOSSARY_CATEGORIES = ['results', 'preflop', 'postflop', 'lines', 'table'] as const
export type GlossaryCategory = (typeof GLOSSARY_CATEGORIES)[number]

export const GLOSSARY_TERMS = {
  profit: 'results',
  roi: 'results',
  itm: 'results',
  abi: 'results',
  cost: 'results',
  fees: 'results',
  tournaments: 'results',
  allinEvDiff: 'results',
  dollarsPerHour: 'results',
  avgFinishPosition: 'results',
  finalTableRate: 'results',
  vpip: 'preflop',
  pfr: 'preflop',
  rfi: 'preflop',
  limp: 'preflop',
  oshove: 'preflop',
  threeBet: 'preflop',
  foldToThreeBet: 'preflop',
  fourBet: 'preflop',
  ats: 'preflop',
  fsteal: 'preflop',
  rsteal: 'preflop',
  cbf: 'postflop',
  cbt: 'postflop',
  fcbf: 'postflop',
  preflopLine: 'lines',
  lineOshove: 'lines',
  lineRfi: 'lines',
  lineSqz: 'lines',
  line3b: 'lines',
  line4b: 'lines',
  line5b: 'lines',
  lineLimp: 'lines',
  lineCallOpen: 'lines',
  lineCall3b: 'lines',
  lineCall4b: 'lines',
  lineCheck: 'lines',
  lineF3b: 'lines',
  lineF4b: 'lines',
  lineFold: 'lines',
  positions: 'table',
  positionGroups: 'table',
  depth: 'table',
  sampleSize: 'table',
} as const satisfies Record<string, GlossaryCategory>

export type GlossaryTerm = keyof typeof GLOSSARY_TERMS

export const GLOSSARY_TERM_IDS = Object.keys(GLOSSARY_TERMS) as GlossaryTerm[]

export function isGlossaryTerm(value: unknown): value is GlossaryTerm {
  return typeof value === 'string' && value in GLOSSARY_TERMS
}
