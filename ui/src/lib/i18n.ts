import ICU from 'i18next-icu'
import { initReactI18next } from 'react-i18next'
import i18next from 'i18next'
import en from '@/locales/en/common.json'
import fr from '@/locales/fr/common.json'

void i18next
  .use(ICU)
  .use(initReactI18next)
  .init({
    resources: {
      fr: { common: fr },
      en: { common: en },
    },
    lng: 'fr',
    fallbackLng: 'fr',
    defaultNS: 'common',
    interpolation: { escapeValue: false },
  })

// M8-3 : l'attribut `lang` du document suit la langue choisie (lecteurs
// d'ecran, cesure, formats natifs).
i18next.on('languageChanged', (lng) => {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = lng
  }
})

export default i18next
