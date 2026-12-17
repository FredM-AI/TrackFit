import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import i18next from '@/lib/i18n'
import * as api from '@/lib/api'
import { formatCentsDelta } from '@/lib/format'
import { LanguageSwitcher } from './LanguageSwitcher'

vi.mock('@/lib/api', () => ({ setUiLanguage: vi.fn().mockResolvedValue(undefined) }))

/** M8-3 : le choix de langue est enregistre et les formats `Intl` suivent
 * la langue de l'app (et plus celle de Windows). */
describe('LanguageSwitcher', () => {
  afterEach(async () => {
    cleanup()
    await i18next.changeLanguage('fr')
  })

  it('persists the chosen language and switches number formats', async () => {
    render(<LanguageSwitcher />)
    expect(formatCentsDelta(123456)).toContain('1')
    expect(formatCentsDelta(123456)).toContain('€')

    fireEvent.change(screen.getByRole('combobox'), { target: { value: 'en' } })

    expect(vi.mocked(api.setUiLanguage)).toHaveBeenCalledWith('en')
    expect(i18next.language).toBe('en')
    expect(formatCentsDelta(123456)).toBe('+€1,234.56')
    await i18next.changeLanguage('fr')
    expect(formatCentsDelta(123456)).toMatch(/^\+1\s234,56\s€$/)
  })
})
