import { cleanup, render, waitFor } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { ProfitCurvePoint } from '@/bindings'
import { ProfitCurveChart } from './ProfitCurveChart'

const chart = { setOption: vi.fn(), resize: vi.fn(), dispose: vi.fn() }
const init = vi.fn(() => chart)
vi.mock('echarts', () => ({ init }))

const POINTS: ProfitCurvePoint[] = [
  {
    started_at: 1_765_800_000_000,
    cumulative_profit_cents: 500,
    cumulative_profit_excluding_bounty_cents: 300,
  } as ProfitCurvePoint,
]

/** Regression (16/12) : les donnees arrivent apres le premier rendu (requete
 * en cours). Le graphe doit s'initialiser a l'arrivee des donnees, pas
 * seulement au montage (sinon la zone reste vide, G1 a G6). */
describe('ProfitCurveChart', () => {
  afterEach(() => {
    cleanup()
    vi.clearAllMocks()
  })

  it('initializes and draws once data arrives after a first empty render', async () => {
    const { rerender } = render(<ProfitCurveChart points={[]} />)
    expect(init).not.toHaveBeenCalled()

    rerender(<ProfitCurveChart points={POINTS} />)

    await waitFor(() => expect(init).toHaveBeenCalledTimes(1))
    await waitFor(() => expect(chart.setOption).toHaveBeenCalled())
  })
})
