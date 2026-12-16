import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { useEchart } from '@/lib/useEchart'
import type { VolumePointPayload } from '@/bindings'

interface VolumeChartProps {
  points: VolumePointPayload[]
}

function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

/** Graphe G6 (PRD §9.2), version "par jour" (M6-3 phase 1 — semaine/mois et
 * heatmap jour x heure differes) : nombre de tournois joues par jour. */
export function VolumeChart({ points }: VolumeChartProps) {
  const { t } = useTranslation()
  const { containerRef, chart } = useEchart(points.length > 0)

  useEffect(() => {
    if (!chart) return
    const textColor = cssVar('--color-text-secondary')
    const primaryColor = cssVar('--color-text-primary')
    const borderColor = cssVar('--color-border')

    chart.setOption({
      backgroundColor: 'transparent',
      textStyle: { color: textColor, fontSize: 10 },
      grid: { left: 32, right: 12, top: 12, bottom: 24 },
      xAxis: {
        type: 'time',
        axisLine: { lineStyle: { color: borderColor } },
        axisLabel: { color: textColor, fontSize: 10 },
        splitLine: { show: false },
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
          data: points.map((p) => [p.day_epoch_ms, p.tournaments_count]),
        },
      ],
    })
  }, [points, chart])

  if (points.length === 0) {
    return <p className="text-xs text-[var(--color-text-secondary)]">{t('results.volume.empty')}</p>
  }

  return <div ref={containerRef} className="h-40 w-full" />
}
