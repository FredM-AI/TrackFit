import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { INVALID_SETTING } from '@/lib/api'
import { useUpdateAppSetting } from '@/lib/settings'

function errorText(err: unknown, t: (key: string) => string): string {
  const message = err instanceof Error ? err.message : String(err)
  return message === INVALID_SETTING ? t('settings.general.invalidValue') : message
}

/** Case a cocher liee a un reglage booleen (M8-1). */
export function ToggleSetting({
  settingKey,
  checked,
  label,
}: {
  settingKey: string
  checked: boolean
  label: string
}) {
  const { t } = useTranslation()
  const update = useUpdateAppSetting()
  return (
    <div className="flex flex-col gap-1">
      <label className="flex items-center gap-2 text-xs">
        <input
          type="checkbox"
          name={settingKey}
          checked={checked}
          disabled={update.isPending}
          onChange={(e) =>
            update.mutate({ key: settingKey, value: e.target.checked ? 'true' : 'false' })
          }
        />
        {label}
      </label>
      {update.isError && (
        <p className="text-xs text-[var(--color-negative)]">{errorText(update.error, t)}</p>
      )}
    </div>
  )
}

/** Champ numerique lie a un reglage entier, enregistre a la sortie du champ
 * ou sur Entree (M8-1). */
export function NumberSetting({
  settingKey,
  value,
  label,
  min,
  max,
}: {
  settingKey: string
  value: number
  label: string
  min: number
  max: number
}) {
  const { t } = useTranslation()
  const update = useUpdateAppSetting()
  const [draft, setDraft] = useState<string | null>(null)

  function commit() {
    if (draft === null) return
    const next = draft.trim()
    setDraft(null)
    if (next !== String(value)) {
      update.mutate({ key: settingKey, value: next })
    }
  }

  return (
    <div className="flex flex-col gap-1">
      <label className="flex items-center justify-between gap-2 text-xs">
        <span>{label}</span>
        <input
          type="number"
          name={settingKey}
          min={min}
          max={max}
          value={draft ?? String(value)}
          disabled={update.isPending}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => {
            if (e.key === 'Enter') commit()
          }}
          className="w-20 rounded border border-[var(--color-border)] bg-[var(--color-surface-1)] px-2 py-1 text-right text-xs tabular-nums"
        />
      </label>
      {update.isError && (
        <p className="text-xs text-[var(--color-negative)]">{errorText(update.error, t)}</p>
      )}
    </div>
  )
}

/** Liste deroulante liee a un reglage textuel (M8-1). */
export function SelectSetting({
  settingKey,
  value,
  label,
  options,
}: {
  settingKey: string
  value: string
  label: string
  options: { value: string; label: string }[]
}) {
  const { t } = useTranslation()
  const update = useUpdateAppSetting()
  return (
    <div className="flex flex-col gap-1">
      <label className="flex items-center justify-between gap-2 text-xs">
        <span>{label}</span>
        <select
          name={settingKey}
          value={value}
          disabled={update.isPending}
          onChange={(e) => update.mutate({ key: settingKey, value: e.target.value })}
          className="rounded border border-[var(--color-border)] bg-[var(--color-surface-1)] px-2 py-1 text-xs"
        >
          {options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
      {update.isError && (
        <p className="text-xs text-[var(--color-negative)]">{errorText(update.error, t)}</p>
      )}
    </div>
  )
}
