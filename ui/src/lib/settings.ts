import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { getAppSettings, updateAppSetting } from '@/lib/api'

/** M8-1 : cle TanStack Query des reglages de l'ecran Parametres. */
export const APP_SETTINGS_QUERY_KEY = ['app-settings']

/** Seuil d'echantillon par defaut (PRD §10.1 : 30 mains). */
export const DEFAULT_MIN_SAMPLE_SIZE = 30

/** Reglages de l'ecran Parametres (M8-1). */
export function useAppSettings() {
  return useQuery({ queryKey: APP_SETTINGS_QUERY_KEY, queryFn: getAppSettings })
}

/** Seuil d'echantillon sous lequel une valeur est grisee (reglable, M8-1). */
export function useMinSampleSize(): number {
  return useAppSettings().data?.min_sample_size ?? DEFAULT_MIN_SAMPLE_SIZE
}

/** Reglages qui changent des valeurs affichees ailleurs (resultats,
 * sessions) : leur mise a jour rafraichit tous les ecrans. */
const KEYS_AFFECTING_OTHER_SCREENS = new Set([
  'ticket_valuation',
  'final_table_seats',
  'session_gap_minutes',
  'min_sample_size',
])

/** Enregistre un reglage et met a jour le cache (M8-1). */
export function useUpdateAppSetting() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ key, value }: { key: string; value: string }) => updateAppSetting(key, value),
    onSuccess: (settings, { key }) => {
      queryClient.setQueryData(APP_SETTINGS_QUERY_KEY, settings)
      if (KEYS_AFFECTING_OTHER_SCREENS.has(key)) {
        void queryClient.invalidateQueries({
          predicate: (query) => query.queryKey[0] !== APP_SETTINGS_QUERY_KEY[0],
        })
      }
    },
  })
}
