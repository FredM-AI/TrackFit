import { cleanup, render, screen } from '@testing-library/react'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { VirtualTable, type VirtualTableColumn } from './VirtualTable'

const COLUMNS: VirtualTableColumn[] = [
  { key: 'name', header: 'Nom', width: 'minmax(200px, 1fr)' },
  { key: 'profit', header: 'Profit', width: '90px', align: 'right' },
]

function renderTable(rowCount: number, onRangeChange = vi.fn()) {
  const result = render(
    <VirtualTable
      columns={COLUMNS}
      rowCount={rowCount}
      rowHeight={32}
      overscan={5}
      onRangeChange={onRangeChange}
      renderRow={(index, rowProps) => (
        <div {...rowProps} data-testid="row">
          <div>{`Tournoi ${index}`}</div>
          <div>{index}</div>
        </div>
      )}
    />,
  )
  return { ...result, onRangeChange }
}

/** M9-6 : un seul element qui defile, en-tete colle a l'interieur, meme
 * grille pour l'en-tete et les lignes, peu de lignes dans le DOM. */
describe('VirtualTable', () => {
  afterEach(cleanup)

  // jsdom ne mesure rien : la zone qui defile fait 320 px de haut.
  const sizes = ['offsetHeight', 'offsetWidth'] as const
  const originals = sizes.map((p) => Object.getOwnPropertyDescriptor(HTMLElement.prototype, p))
  beforeAll(() => {
    for (const p of sizes) {
      Object.defineProperty(HTMLElement.prototype, p, {
        configurable: true,
        get: () => (p === 'offsetHeight' ? 320 : 1000),
      })
    }
  })
  afterAll(() => {
    sizes.forEach((p, i) => {
      const original = originals[i]
      if (original) Object.defineProperty(HTMLElement.prototype, p, original)
    })
  })

  it('scrolls in a single container that holds a sticky header', () => {
    const { container } = renderTable(80_000)

    const scrollers = container.querySelectorAll(
      '.overflow-auto, .overflow-x-auto, .overflow-y-auto, .overflow-scroll',
    )
    expect(scrollers).toHaveLength(1)
    const scroller = scrollers[0]

    const header = screen.getByRole('row')
    expect(scroller?.contains(header)).toBe(true)
    expect(header.className).toContain('sticky')
    expect(screen.getAllByRole('columnheader').map((h) => h.textContent)).toEqual(['Nom', 'Profit'])
  })

  it('shares the grid between the header and the rows', () => {
    renderTable(10)
    const header = screen.getByRole('row')
    const rows = screen.getAllByTestId('row')
    expect(rows.length).toBeGreaterThan(0)
    for (const row of rows) {
      expect(row.style.gridTemplateColumns).toBe(header.style.gridTemplateColumns)
      expect(row.style.width).toBe('100%')
    }
    expect(header.style.gridTemplateColumns).toBe('minmax(200px, 1fr) 90px')
  })

  it('keeps only the visible rows in the DOM and reports their range', () => {
    const { onRangeChange } = renderTable(80_000)
    const rows = screen.getAllByTestId('row')
    expect(rows.length).toBeGreaterThan(0)
    expect(rows.length).toBeLessThanOrEqual(200)
    expect(screen.getByText('Tournoi 0')).toBeInTheDocument()
    expect(onRangeChange).toHaveBeenLastCalledWith(0, rows.length - 1)
  })
})
