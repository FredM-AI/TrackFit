import { useEffect, useRef, useState } from 'react'
import type { ECharts } from 'echarts'

/** Instance ECharts liee a un conteneur, creee **quand les donnees sont
 * disponibles** (`hasData`) et detruite quand elles disparaissent.
 *
 * Correctif du 16/12 : les graphes initialisaient ECharts une seule fois au
 * montage. Or, au premier rendu, la requete est encore en cours : le
 * composant affiche son message « vide » sans conteneur, l'initialisation
 * echoue en silence, et quand les donnees arrivent la zone du graphe reste
 * vide (G1 a G6 sur l'ecran Resultats).
 *
 * `echarts` est importe dynamiquement : librairie lourde, chargee seulement
 * quand un graphe a vraiment quelque chose a afficher. */
export function useEchart(hasData: boolean) {
  const containerRef = useRef<HTMLDivElement>(null)
  const [chart, setChart] = useState<ECharts | null>(null)

  useEffect(() => {
    if (!hasData || !containerRef.current) return undefined
    let cancelled = false
    let instance: ECharts | undefined

    void import('echarts').then((echarts) => {
      if (cancelled || !containerRef.current) return
      instance = echarts.init(containerRef.current)
      setChart(instance)
    })

    const handleResize = () => instance?.resize()
    window.addEventListener('resize', handleResize)
    return () => {
      cancelled = true
      window.removeEventListener('resize', handleResize)
      instance?.dispose()
      setChart(null)
    }
  }, [hasData])

  return { containerRef, chart }
}
