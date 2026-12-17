import { createFileRoute } from '@tanstack/react-router'
import { isGlossaryTerm } from '@/lib/glossary'
import { GlossaryPage } from '@/screens/Glossary'

/** M9-7 : `/glossary?term=roi` ouvre directement le Glossaire sur un terme. */
export const Route = createFileRoute('/glossary')({
  validateSearch: (search: Record<string, unknown>) => ({
    term: isGlossaryTerm(search.term) ? search.term : undefined,
  }),
  component: GlossaryPage,
})
