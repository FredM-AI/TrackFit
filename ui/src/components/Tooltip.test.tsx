import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import type { ReactNode } from 'react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import * as api from '@/lib/api'
import { LowSample } from './LowSample'
import { GlossaryTip } from './Tooltip'

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children, search }: { children: ReactNode; search?: { term?: string } }) => (
    <a href={`/glossary?term=${search?.term ?? ''}`}>{children}</a>
  ),
}))

vi.mock('@/lib/api', () => ({ getAppSettings: vi.fn() }))

const mocked = vi.mocked(api)

function withQueryClient(children: ReactNode) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(<QueryClientProvider client={queryClient}>{children}</QueryClientProvider>)
}

describe('GlossaryTip (M9-7)', () => {
  afterEach(cleanup)

  it('opens on keyboard focus, describes its trigger and links to the glossary', () => {
    render(<GlossaryTip term="roi">ROI</GlossaryTip>)
    const trigger = screen.getByText('ROI')
    expect(trigger).toHaveAttribute('tabindex', '0')
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument()

    fireEvent.focus(trigger)
    const tooltip = screen.getByRole('tooltip')
    expect(trigger).toHaveAttribute('aria-describedby', tooltip.id)
    expect(tooltip).toHaveTextContent('tournois payants uniquement')
    expect(screen.getByRole('link', { name: 'Voir le glossaire' })).toHaveAttribute(
      'href',
      '/glossary?term=roi',
    )

    fireEvent.keyDown(trigger, { key: 'Escape' })
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument()
    expect(trigger).not.toHaveAttribute('aria-describedby')
  })

  it('opens on hover and closes when the pointer leaves', () => {
    render(<GlossaryTip term="itm">ITM</GlossaryTip>)
    const wrapper = screen.getByText('ITM').parentElement as HTMLElement
    fireEvent.mouseEnter(wrapper)
    expect(screen.getByRole('tooltip')).toBeInTheDocument()
    fireEvent.mouseLeave(wrapper)
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument()
  })
})

describe('LowSample (M9-7)', () => {
  afterEach(cleanup)

  function settings(threshold: number) {
    mocked.getAppSettings.mockResolvedValue({
      realtime_import: true,
      close_to_tray: true,
      session_gap_minutes: 30,
      min_sample_size: 30,
      min_results_sample: threshold,
      ticket_valuation: 'face',
      final_table_seats: 9,
      backup_retention: 4,
      backup_day: 1,
      backup_hour: 12,
    })
  }

  it('greys a value below the threshold and explains why', async () => {
    settings(30)
    const { container } = withQueryClient(<LowSample tournaments={12}>+13,5 %</LowSample>)
    const value = await screen.findByText('+13,5 %')
    expect(container.querySelector('[data-low-sample]')).not.toBeNull()
    fireEvent.focus(value)
    expect(screen.getByRole('tooltip')).toHaveTextContent('Échantillon faible : 12 tournois (seuil 30)')
  })

  it('shows the value as is from the threshold up', async () => {
    settings(30)
    const { container } = withQueryClient(<LowSample tournaments={30}>+13,5 %</LowSample>)
    await vi.waitFor(() => expect(mocked.getAppSettings).toHaveBeenCalled())
    expect(await screen.findByText('+13,5 %')).toBeInTheDocument()
    await vi.waitFor(() => expect(container.querySelector('[data-low-sample]')).toBeNull())
  })
})
