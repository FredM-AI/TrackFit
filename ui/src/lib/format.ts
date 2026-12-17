/** Formatage des nombres affiches (PRD §16 : "chiffres en police tabulaire",
 * pas de logique de style ici — seulement la valeur textuelle). M8-3 (PRD
 * §17.5) : la locale suit la langue choisie dans l'app (`fr-FR` ou `en-GB`,
 * formats europeens), plus celle de Windows. La devise reste l'euro. */

import i18next from 'i18next'

/** Locale `Intl` de la langue courante de l'app. */
export function appLocale(): string {
  return i18next.language === 'en' ? 'en-GB' : 'fr-FR'
}

const DASH = '—'

/* M9-1 : chaque valeur affichee est soit une QUANTITE (buy-in, frais, ABI,
 * gains, stats en %, profondeur, equite…), soit un ECART qui peut etre un
 * gain ou une perte (profit, ROI, €/h, ecart EV, resultat d'une main). Le
 * « + » n'apparait que sur les ecarts ; le « − » est toujours affiche. Pas
 * de fonction « par defaut » : chaque appel choisit explicitement. */

type Sign = 'auto' | 'exceptZero'
type Maybe = number | null | undefined

function euros(cents: number, sign: Sign, fractionDigits: number): string {
  return new Intl.NumberFormat(appLocale(), {
    style: 'currency',
    currency: 'EUR',
    signDisplay: sign,
    minimumFractionDigits: fractionDigits,
    maximumFractionDigits: fractionDigits,
  }).format(cents / 100)
}

function percent(ratio: number, sign: Sign): string {
  return new Intl.NumberFormat(appLocale(), {
    style: 'percent',
    maximumFractionDigits: 1,
    signDisplay: sign,
  }).format(ratio)
}

function bigBlinds(bb: number, sign: Sign): string {
  return `${new Intl.NumberFormat(appLocale(), {
    maximumFractionDigits: 1,
    signDisplay: sign,
  }).format(bb)} bb`
}

/** Montant en euros sans « + » (buy-in, coût, frais, ABI, gains…). */
export function formatCentsAmount(cents: Maybe): string {
  return cents == null ? DASH : euros(cents, 'auto', 2)
}

/** Gain ou perte en euros, signé (profit, résultat d'une session…). */
export function formatCentsDelta(cents: Maybe): string {
  return cents == null ? DASH : euros(cents, 'exceptZero', 2)
}

/** Graduation d'axe en euros : ni « + » ni centimes. */
export function formatCentsAxis(cents: number): string {
  return euros(cents, 'auto', 0)
}

/** Gain horaire, signé. */
export function formatCentsPerHourDelta(centsPerHour: Maybe): string {
  return centsPerHour == null ? DASH : `${euros(centsPerHour, 'exceptZero', 2)}/h`
}

/** Taux sans « + » (ITM, stats, équité…). */
export function formatPercentRate(ratio: Maybe): string {
  return ratio == null ? DASH : percent(ratio, 'auto')
}

/** Rendement signé (ROI et variantes). */
export function formatPercentDelta(ratio: Maybe): string {
  return ratio == null ? DASH : percent(ratio, 'exceptZero')
}

/** Quantité en bb sans « + » (profondeur, tapis). */
export function formatBbAmount(bb: Maybe): string {
  return bb == null ? DASH : bigBlinds(bb, 'auto')
}

/** Gain ou perte en bb, signé (résultat d'une main, écart EV). */
export function formatBbDelta(bb: Maybe): string {
  return bb == null ? DASH : bigBlinds(bb, 'exceptZero')
}

export function formatCount(n: number | null | undefined): string {
  if (n == null) return DASH
  return new Intl.NumberFormat(appLocale()).format(n)
}

export function formatDate(epochMs: number | null | undefined): string {
  if (epochMs == null) return DASH
  return new Intl.DateTimeFormat(appLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(epochMs),
  )
}

export function formatDurationMs(ms: number): string {
  const totalMinutes = Math.round(ms / 60_000)
  const hours = Math.floor(totalMinutes / 60)
  const minutes = totalMinutes % 60
  return `${hours}h${String(minutes).padStart(2, '0')}`
}

/** Classe de couleur signee (D15) : les tokens `--color-positive/negative`
 * valent la meme couleur monochrome par defaut et ne divergent qu'en mode
 * "couleurs semantiques" optionnel — le signe reste toujours visible via
 * les formats `…Delta` ci-dessus, jamais uniquement via la couleur. */
export function signedValueClassName(value: number): string {
  if (value > 0) return 'text-[var(--color-positive)] font-semibold'
  if (value < 0) return 'text-[var(--color-negative)] font-semibold'
  return ''
}
