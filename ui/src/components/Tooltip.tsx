import { Link } from '@tanstack/react-router'
import { type FocusEvent, type ReactNode, useId, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { GlossaryTerm } from '@/lib/glossary'

/** Infobulle accessible (M9-7) : s'ouvre au survol et au focus clavier,
 * se ferme avec Echap ; le declencheur est decrit par l'infobulle
 * (`aria-describedby`). Le lien « Voir le glossaire » reste atteignable a
 * la souris (l'infobulle est dans la zone survolee) et au clavier
 * (tabulation depuis le declencheur). */
export function Tooltip({
  content,
  glossaryTerm,
  children,
}: {
  content: ReactNode
  glossaryTerm?: GlossaryTerm
  children: ReactNode
}) {
  const { t } = useTranslation()
  const id = useId()
  const [open, setOpen] = useState(false)

  function handleBlur(event: FocusEvent<HTMLSpanElement>) {
    if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false)
  }

  return (
    <span
      className="relative inline-flex max-w-full"
      onMouseEnter={() => setOpen(true)}
      onMouseLeave={() => setOpen(false)}
      onFocus={() => setOpen(true)}
      onBlur={handleBlur}
      onKeyDown={(event) => {
        if (event.key === 'Escape') setOpen(false)
      }}
    >
      <span
        tabIndex={0}
        aria-describedby={open ? id : undefined}
        className="cursor-help truncate underline decoration-dotted underline-offset-2"
      >
        {children}
      </span>
      {open && (
        <span
          id={id}
          role="tooltip"
          className="absolute left-0 top-full z-20 mt-1 flex w-64 flex-col gap-1 whitespace-normal rounded border border-[var(--color-border)] bg-[var(--color-surface-3)] p-2 text-left text-xs font-normal normal-case text-[var(--color-text-primary)] shadow"
        >
          <span>{content}</span>
          {glossaryTerm && (
            <Link to="/glossary" search={{ term: glossaryTerm }} className="underline">
              {t('glossary:seeGlossary')}
            </Link>
          )}
        </span>
      )}
    </span>
  )
}

/** En-tete ou libelle explique par une entree du Glossaire. */
export function GlossaryTip({ term, children }: { term: GlossaryTerm; children: ReactNode }) {
  const { t } = useTranslation()
  return (
    <Tooltip content={t(`glossary:terms.${term}.definition`)} glossaryTerm={term}>
      {children}
    </Tooltip>
  )
}
