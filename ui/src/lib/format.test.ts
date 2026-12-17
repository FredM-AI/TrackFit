import i18next from '@/lib/i18n'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import {
  formatBbAmount,
  formatBbDelta,
  formatCentsAmount,
  formatCentsAxis,
  formatCentsDelta,
  formatCentsPerHourDelta,
  formatPercentDelta,
  formatPercentRate,
} from '@/lib/format'

// Intl separe les milliers et la devise par des espaces insecables : on
// normalise pour comparer des chaines lisibles.
const plain = (s: string) => s.replace(/[\u00a0\u202f]/g, ' ')

describe('format (M9-1) — French', () => {
  beforeAll(async () => {
    await i18next.changeLanguage('fr')
  })

  it('amounts never show a plus sign, keep the minus sign', () => {
    expect(plain(formatCentsAmount(500))).toBe('5,00 €')
    expect(plain(formatCentsAmount(-500))).toBe('-5,00 €')
    expect(plain(formatCentsAmount(0))).toBe('0,00 €')
    expect(formatCentsAmount(null)).toBe('—')
    expect(plain(formatPercentRate(0.328))).toBe('32,8 %')
    expect(plain(formatPercentRate(0))).toBe('0 %')
    expect(formatPercentRate(undefined)).toBe('—')
    expect(plain(formatBbAmount(16.4))).toBe('16,4 bb')
    expect(formatBbAmount(null)).toBe('—')
  })

  it('deltas show a plus sign on gains and a minus sign on losses', () => {
    expect(plain(formatCentsDelta(125))).toBe('+1,25 €')
    expect(plain(formatCentsDelta(-400))).toBe('-4,00 €')
    expect(plain(formatCentsDelta(0))).toBe('0,00 €')
    expect(formatCentsDelta(null)).toBe('—')
    expect(plain(formatPercentDelta(0.135))).toBe('+13,5 %')
    expect(plain(formatPercentDelta(-1))).toBe('-100 %')
    expect(plain(formatBbDelta(-18.1))).toBe('-18,1 bb')
    expect(plain(formatBbDelta(3.7))).toBe('+3,7 bb')
    expect(plain(formatCentsPerHourDelta(47))).toBe('+0,47 €/h')
    expect(formatCentsPerHourDelta(null)).toBe('—')
  })

  it('axis labels have no sign and no cents', () => {
    expect(plain(formatCentsAxis(40_000))).toBe('400 €')
    expect(plain(formatCentsAxis(-10_000))).toBe('-100 €')
    expect(plain(formatCentsAxis(0))).toBe('0 €')
  })
})

describe('format (M9-1) — English', () => {
  beforeAll(async () => {
    await i18next.changeLanguage('en')
  })
  afterAll(async () => {
    await i18next.changeLanguage('fr')
  })

  it('uses English separators, same sign rules', () => {
    expect(formatCentsAmount(123456)).toBe('€1,234.56')
    expect(formatCentsDelta(123456)).toBe('+€1,234.56')
    expect(formatCentsDelta(-500)).toBe('-€5.00')
    expect(formatPercentRate(0.328)).toBe('32.8%')
    expect(formatPercentDelta(0.135)).toBe('+13.5%')
    expect(formatBbAmount(16.4)).toBe('16.4 bb')
    expect(formatCentsAxis(40_000)).toBe('€400')
  })
})
