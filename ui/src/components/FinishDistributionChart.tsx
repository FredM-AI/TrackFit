import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { useEchart } from '@/lib/useEchart'
import type { FinishPercentileBucketPayload } from '@/bindings'

interface FinishDistributionChartProps {
  buckets: FinishPercentileBucketPayload[]
}

function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

/** Graphe G5 (PRD §9.2, M6-3 phase 2) : distribution des places de sortie
 * en percentile du nombre d'inscrits (0 % = victoire, 100 % = sortie la plus
 * precoce). Pas de mise en evidence de "la bulle" : bloquee, voir
 * `docs/BACKLOG.md` (M6-3) et `gr_analytics::results` (`paid_places` jamais
 * renseigne, absent du format de summary Winamax). */
export function FinishDistributionChart({ buckets }: FinishDistributionChartProps) {
  const { t } = useTranslation()
  const { containerRef, chart } = useEchart(buckets.length > 0)

  useEffect(() => {
    if (!chart) return
    const textColor = cssVar('--color-text-secondary')
    const primaryColor = cssVar('--color-text-primary')
    const borderColor = cssVar('--color-border')

    chart.setOption({
      backgroundColor: 'transparent',
      textStyle: { color: textColor, fontSize: 10 },
      grid: { left: 32, right: 12, top: 12, bottom: 32 },
      xAxis: {
        type: 'category',
        data: buckets.map((b) => `${b.floor_percent}–${b.floor_percent + 10}%`),
        axisLine: { lineStyle: { color: borderColor } },
        axisLabel: { color: textColor, fontSize: 10 },
      },
      yAxis: {
        type: 'value',
        minInterval: 1,
        axisLine: { show: false },
        axisLabel: { color: textColor, fontSize: 10 },
        splitLine: { lineStyle: { color: borderColor } },
      },
      tooltip: { trigger: 'axis' },
      series: [
        {
          type: 'bar',
          itemStyle: { color: primaryColor },
          data: buckets.map((b) => b.tournaments_count),
        },
      ],
    })
  }, [buckets, chart])

  if (buckets.length === 0) {
    return (
      <p className="text-xs text-[var(--color-text-secondary)]">{t('results.finishDistribution.empty')}</p>
    )
  }

  return <div ref={containerRef} className="h-40 w-full" />
}
