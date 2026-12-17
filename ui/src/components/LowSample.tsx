import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Tooltip } from '@/components/Tooltip'
import { useMinResultsSample } from '@/lib/settings'

/** Valeur de resultat (ROI, ITM, €/h, place moyenne, % de tables finales)
 * grisee sous le seuil d'echantillon en tournois (M9-7), avec une
 * infobulle « Echantillon faible : N tournois (seuil S) ». Au-dessus du
 * seuil, la valeur est affichee telle quelle. */
export function LowSample({
  tournaments,
  children,
}: {
  tournaments: number
  children: ReactNode
}) {
  const { t } = useTranslation()
  const threshold = useMinResultsSample()
  if (tournaments >= threshold) return <>{children}</>
  return (
    <span data-low-sample className="text-[var(--color-text-secondary)]">
      <Tooltip
        content={t('sample.lowResults', { count: tournaments, threshold })}
        glossaryTerm="sampleSize"
      >
        {children}
      </Tooltip>
    </span>
  )
}
