import { describe, expect, it } from 'vitest'
import { ariaSort, nextSort, sortRows } from './sort'

describe('sort (M9-4)', () => {
  it('toggles ascending then descending on the same header', () => {
    const first = nextSort(null, 'profit')
    expect(first).toEqual({ key: 'profit', dir: 'asc' })
    const second = nextSort(first, 'profit')
    expect(second).toEqual({ key: 'profit', dir: 'desc' })
    expect(nextSort(second, 'profit')).toEqual({ key: 'profit', dir: 'asc' })
    expect(nextSort(second, 'name')).toEqual({ key: 'name', dir: 'asc' })
    expect(ariaSort(second, 'profit')).toBe('descending')
    expect(ariaSort(second, 'name')).toBe('none')
  })

  it('sorts a euro column by value, not by its formatted text', () => {
    // En texte, « 10,00 € » viendrait avant « 2,50 € » et « -5,00 € » serait mal place.
    const rows = [
      { id: 'a', profit_cents: 1000 },
      { id: 'b', profit_cents: 250 },
      { id: 'c', profit_cents: -500 },
      { id: 'd', profit_cents: 12_345 },
    ]
    const value = (row: (typeof rows)[number]) => row.profit_cents
    expect(sortRows(rows, { key: 'profit', dir: 'asc' }, value).map((r) => r.id)).toEqual([
      'c',
      'b',
      'a',
      'd',
    ])
    expect(sortRows(rows, { key: 'profit', dir: 'desc' }, value).map((r) => r.id)).toEqual([
      'd',
      'a',
      'b',
      'c',
    ])
  })

  it('keeps missing values last in both directions and sorts text naturally', () => {
    const rows = [{ v: null }, { v: 'Table 10' }, { v: 'table 2' }, { v: undefined }]
    const value = (row: (typeof rows)[number]) => row.v
    expect(sortRows(rows, { key: 'v', dir: 'asc' }, value).map((r) => r.v)).toEqual([
      'table 2',
      'Table 10',
      null,
      undefined,
    ])
    expect(sortRows(rows, { key: 'v', dir: 'desc' }, value).map((r) => r.v)).toEqual([
      'Table 10',
      'table 2',
      null,
      undefined,
    ])
  })

  it('keeps the original order without a sort', () => {
    const rows = [3, 1, 2]
    expect(sortRows(rows, null, (n) => n)).toEqual([3, 1, 2])
  })
})
