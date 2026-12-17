import ICU from 'i18next-icu'
import { initReactI18next } from 'react-i18next'
import i18next from 'i18next'
import en from '@/locales/en/common.json'
import enGlossary from '@/locales/en/glossary.json'
import fr from '@/locales/fr/common.json'
import frGlossary from '@/locales/fr/glossary.json'

void i18next
  .use(ICU)
  .use(initReactI18next)
  .init({
    resources: {
      // M9-7 : definitions du Glossaire, dans leur propre espace de noms.
      fr: { common: fr, glossary: frGlossary },
      en: { common: en, glossary: enGlossary },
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
