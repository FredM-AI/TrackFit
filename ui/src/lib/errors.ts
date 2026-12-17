/** Traduction des erreurs renvoyees par les commandes Tauri (M9-5, PRD
 * §17.5). Le backend renvoie `{ code, params }` (`CommandError`, genere
 * depuis Rust) ; le texte affiche vient toujours des locales FR/EN. Tout ce
 * qui n'est pas un code connu (ancienne erreur texte, exception JS) devient
 * le message generique `errors.internal`, qui renvoie vers le journal. */

import type { TFunction } from 'i18next'
import type { CommandError, ErrorCode } from '@/bindings'

/** Tous les codes connus. Un `Record` exhaustif : un code ajoute cote Rust
 * ne compile pas tant qu'il n'est pas liste ici (et traduit, voir test). */
export const ERROR_CODES: Record<ErrorCode, true> = {
  internal: true,
  database_error: true,
  data_dir_unavailable: true,
  import_already_running: true,
  invalid_setting: true,
  unsupported_language: true,
  backup_file_error: true,
  backup_corrupted: true,
  backup_not_found: true,
  import_error_not_found: true,
  import_error_not_reparsable: true,
  analytics_unavailable: true,
  file_unreadable: true,
}

/** `true` si `err` est une `CommandError` avec un code connu. */
export function isCommandError(err: unknown): err is CommandError {
  if (typeof err !== 'object' || err === null) return false
  const code = (err as { code?: unknown }).code
  return typeof code === 'string' && Object.prototype.hasOwnProperty.call(ERROR_CODES, code)
}

/** `true` si `err` est l'erreur de commande `code`. */
export function hasErrorCode(err: unknown, code: ErrorCode): boolean {
  return isCommandError(err) && err.code === code
}

/** Message traduit pour n'importe quelle erreur d'une commande. */
export function errorMessage(err: unknown, t: TFunction): string {
  if (!isCommandError(err)) return t('errors.internal')
  return t(`errors.${err.code}`, err.params)
}
