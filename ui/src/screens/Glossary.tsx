import { useSearch } from '@tanstack/react-router'
import { useEffect, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  GLOSSARY_CATEGORIES,
  GLOSSARY_TERM_IDS,
  GLOSSARY_TERMS,
  type GlossaryTerm,
} from '@/lib/glossary'

/** Texte sans accents ni majuscules, pour la recherche. */
function normalize(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
}

/** Ecran Glossaire (M9-7) : toutes les definitions utilisees dans
 * l'application, par categorie, avec recherche ; `term` ouvre l'ecran sur
 * un terme (lien « Voir le glossaire » des infobulles). */
export function Glossary({ term }: { term?: GlossaryTerm }) {
  const { t } = useTranslation('glossary')
  const [query, setQuery] = useState('')

  const visible = useMemo(() => {
    const needle = normalize(query.trim())
    if (!needle) return GLOSSARY_TERM_IDS
    return GLOSSARY_TERM_IDS.filter((id) =>
      normalize(`${t(`terms.${id}.name`)} ${t(`terms.${id}.definition`)}`).includes(needle),
    )
  }, [query, t])

  useEffect(() => {
    if (!term) return
    document.getElementById(`glossary-${term}`)?.scrollIntoView?.({ block: 'center' })
  }, [term])

  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-4 p-6">
      <h1 className="text-base font-semibold">{t('title')}</h1>
      <p className="text-xs text-[var(--color-text-secondary)]">{t('intro')}</p>
      <input
        type="search"
        name="glossary-search"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder={t('search')}
        aria-label={t('search')}
        className="rounded border border-[var(--color-border)] bg-[var(--color-surface-1)] px-2 py-1 text-sm"
      />
      {visible.length === 0 && (
        <p className="text-xs text-[var(--color-text-secondary)]">{t('noMatch')}</p>
      )}
      {GLOSSARY_CATEGORIES.map((category) => {
        const ids = visible.filter((id) => GLOSSARY_TERMS[id] === category)
        if (ids.length === 0) return null
        return (
          <section key={category} className="flex flex-col gap-2">
            <h2 className="text-sm font-medium">{t(`categories.${category}`)}</h2>
            <dl className="flex flex-col gap-2">
              {ids.map((id) => (
                <div
                  key={id}
                  id={`glossary-${id}`}
                  aria-current={id === term ? 'true' : undefined}
                  className={`rounded border p-2 text-xs ${
                    id === term
                      ? 'border-[var(--color-accent)] bg-[var(--color-surface-3)]'
                      : 'border-[var(--color-border)] bg-[var(--color-surface-2)]'
                  }`}
                >
                  <dt className="font-medium">{t(`terms.${id}.name`)}</dt>
                  <dd className="text-[var(--color-text-secondary)]">{t(`terms.${id}.definition`)}</dd>
                </div>
              ))}
            </dl>
          </section>
        )
      })}
    </div>
  )
}

/** Route `/glossary` : lit le terme demande dans l'URL. */
export function GlossaryPage() {
  const { term } = useSearch({ from: '/glossary' })
  return <Glossary term={term} />
}
