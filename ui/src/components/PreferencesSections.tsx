import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { LanguageSwitcher } from '@/components/LanguageSwitcher'
import { NumberSetting, SelectSetting, ToggleSetting } from '@/components/SettingFields'
import { useAppSettings } from '@/lib/settings'

function Section({ title, intro, children }: { title: string; intro?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
      <h2 className="text-sm font-medium">{title}</h2>
      {intro && <p className="text-xs text-[var(--color-text-secondary)]">{intro}</p>}
      {children}
    </section>
  )
}

/** M8-1 (PRD §13.9) : sections Import, Stats, Resultats et Affichage de
 * l'ecran Parametres. Chaque champ est enregistre des qu'il change. */
export function PreferencesSections() {
  const { t } = useTranslation()
  const settingsQuery = useAppSettings()
  const settings = settingsQuery.data
  if (!settings) {
    return null
  }

  return (
    <div className="flex flex-col gap-6">
      <Section title={t('settings.general.importTitle')}>
        <ToggleSetting
          settingKey="realtime_import"
          checked={settings.realtime_import}
          label={t('settings.general.realtimeImport')}
        />
        <ToggleSetting
          settingKey="close_to_tray"
          checked={settings.close_to_tray}
          label={t('settings.general.closeToTray')}
        />
      </Section>

      <Section title={t('settings.general.statsTitle')}>
        <NumberSetting
          settingKey="session_gap_minutes"
          value={settings.session_gap_minutes}
          label={t('settings.general.sessionGap')}
          min={5}
          max={600}
        />
        <NumberSetting
          settingKey="min_sample_size"
          value={settings.min_sample_size}
          label={t('settings.general.minSampleSize')}
          min={1}
          max={10000}
        />
        <NumberSetting
          settingKey="min_results_sample"
          value={settings.min_results_sample}
          label={t('settings.general.minResultsSample')}
          min={1}
          max={10000}
        />
      </Section>

      <Section title={t('settings.general.resultsTitle')}>
        <SelectSetting
          settingKey="ticket_valuation"
          value={settings.ticket_valuation}
          label={t('settings.general.ticketValuation')}
          options={[
            { value: 'face', label: t('settings.general.ticketValuationFace') },
            { value: 'zero', label: t('settings.general.ticketValuationZero') },
          ]}
        />
        <NumberSetting
          settingKey="final_table_seats"
          value={settings.final_table_seats}
          label={t('settings.general.finalTableSeats')}
          min={2}
          max={10}
        />
      </Section>

      <Section title={t('settings.general.displayTitle')}>
        <div className="flex items-center justify-between gap-2 text-xs">
          <span>{t('language.label')}</span>
          <LanguageSwitcher />
        </div>
      </Section>
    </div>
  )
}
