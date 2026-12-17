import { afterAll, describe, expect, it } from 'vitest'
import type { CommandError, ErrorCode } from '@/bindings'
import i18next from '@/lib/i18n'
import { ERROR_CODES, errorMessage } from '@/lib/errors'
import en from '@/locales/en/common.json'
import fr from '@/locales/fr/common.json'

const t = i18next.t.bind(i18next)
const err = (code: ErrorCode, params: Record<string, string> = {}): CommandError => ({ code, params })

/** M9-5 : les commandes renvoient un code, jamais un texte a afficher ; l'UI
 * le traduit. */
describe('errorMessage', () => {
  afterAll(async () => {
    await i18next.changeLanguage('fr')
  })

  it('translates a code with its parameters, in French and in English', async () => {
    await i18next.changeLanguage('fr')
    expect(errorMessage(err('import_already_running'), t)).toBe('Un import est déjà en cours.')
    expect(errorMessage(err('backup_not_found', { name: 'b.db.zst' }), t)).toContain('b.db.zst')

    await i18next.changeLanguage('en')
    expect(errorMessage(err('import_already_running'), t)).toBe('An import is already running.')
  })

  it('falls back to the generic message for unknown codes and non-command errors', async () => {
    await i18next.changeLanguage('en')
    const generic = errorMessage(err('internal'), t)
    expect(errorMessage({ code: 'not_a_code', params: {} }, t)).toBe(generic)
    expect(errorMessage(new Error('boom'), t)).toBe(generic)
    expect(errorMessage('some French text from an old backend', t)).toBe(generic)
  })

  it('has a French and an English text for every error code', () => {
    // ERROR_CODES est un Record<ErrorCode, …> : un code ajoute cote Rust ne
    // compile pas tant qu'il n'y figure pas, et ce test exige ses textes.
    for (const code of Object.keys(ERROR_CODES) as ErrorCode[]) {
      expect(fr.errors[code], `fr ${code}`).toBeTruthy()
      expect(en.errors[code], `en ${code}`).toBeTruthy()
    }
  })
})
