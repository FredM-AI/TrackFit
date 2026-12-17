import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import i18next from '@/lib/i18n'
import { GLOSSARY_TERM_IDS } from '@/lib/glossary'
import { Glossary } from './Glossary'

vi.mock('@tanstack/react-router', () => ({ useSearch: () => ({}) }))

/** M9-7 : l'ecran Glossaire montre chaque terme (donc chaque terme d'une
 * infobulle), filtre par recherche et ouvre directement sur un terme. */
describe('Glossary', () => {
  afterEach(cleanup)

  it('lists every glossary term with its definition', () => {
    const { container } = render(<Glossary />)
    for (const id of GLOSSARY_TERM_IDS) {
      const entry = container.querySelector(`#glossary-${id}`)
      expect(entry, id).not.toBeNull()
      expect(entry).toHaveTextContent(i18next.t(`glossary:terms.${id}.definition`))
    }
  })

  it('filters by a search ignoring accents and case', () => {
    render(<Glossary />)
    fireEvent.change(screen.getByRole('searchbox', { name: 'Rechercher un terme' }), {
      target: { value: 'ECHANTILLON' },
    })
    const terms = screen.getAllByRole('term').map((el) => el.textContent)
    expect(terms).toContain('Échantillon')
    expect(terms).not.toContain('VPIP')
  })

  it('opens on the requested term', () => {
    const { container } = render(<Glossary term="ats" />)
    const entry = container.querySelector('#glossary-ats') as HTMLElement
    expect(entry).toHaveAttribute('aria-current', 'true')
    expect(within(entry).getByRole('term')).toHaveTextContent('ATS')
  })
})
