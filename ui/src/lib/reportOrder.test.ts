import { describe, expect, it } from 'vitest'
import type { ReportRowPayload } from '@/bindings'
import { orderReportRows } from './reportOrder'

function row(...dimension_values: (string | null)[]): ReportRowPayload {
  return { dimension_values, cells: [] }
}

describe('orderReportRows (M9-4)', () => {
  it('lists position groups in table order, missing values last', () => {
    const rows = [row('MP'), row(null), row('Blinds'), row('LP'), row('EP')]
    expect(orderReportRows(rows).map((r) => r.dimension_values[0])).toEqual([
      'EP',
      'MP',
      'LP',
      'Blinds',
      null,
    ])
  })

  it('lists depth brackets by their bounds, not by their label', () => {
    // Ordre alphabetique : « 10-15 », « 100+ », « 15-25 »... « <10 ».
    const labels = ['100+', '15-25', '<10', '60-80', '10-15', '25-40', '80-100', '40-60', null]
    const ordered = orderReportRows(labels.map((l) => row(l))).map((r) => r.dimension_values[0])
    expect(ordered).toEqual([
      '<10',
      '10-15',
      '15-25',
      '25-40',
      '40-60',
      '60-80',
      '80-100',
      '100+',
      null,
    ])
  })

  it('orders by depth then by position for two-dimension reports', () => {
    const rows = [row('15-25', 'LP'), row('<10', 'LP'), row('15-25', 'EP'), row('<10', 'Blinds')]
    expect(orderReportRows(rows).map((r) => r.dimension_values.join(' '))).toEqual([
      '<10 LP',
      '<10 Blinds',
      '15-25 EP',
      '15-25 LP',
    ])
  })
})
