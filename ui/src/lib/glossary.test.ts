import { describe, expect, it } from 'vitest'
import enCommon from '@/locales/en/common.json'
import enGlossary from '@/locales/en/glossary.json'
import frCommon from '@/locales/fr/common.json'
import frGlossary from '@/locales/fr/glossary.json'
import { GLOSSARY_CATEGORIES, GLOSSARY_TERM_IDS, GLOSSARY_TERMS, isGlossaryTerm } from './glossary'

/** M9-7 : chaque terme du Glossaire a un nom et une definition en FR et en
 * EN ; chaque acronyme affiche (KPIs, mesures des rapports) a son entree. */
describe('glossary', () => {
  it('defines every term in French and English, and nothing else', () => {
    for (const glossary of [frGlossary, enGlossary]) {
      expect(Object.keys(glossary.terms).sort()).toEqual([...GLOSSARY_TERM_IDS].sort())
      for (const id of GLOSSARY_TERM_IDS) {
        const entry = glossary.terms[id]
        expect(entry.name.trim(), id).not.toBe('')
        expect(entry.definition.trim().length, id).toBeGreaterThan(10)
      }
      for (const category of GLOSSARY_CATEGORIES) {
        expect(glossary.categories[category].trim()).not.toBe('')
      }
    }
  })

  it('has an entry for every report measure shown on screen', () => {
    for (const common of [frCommon, enCommon]) {
      for (const measure of Object.keys(common.reports.measures)) {
        expect(isGlossaryTerm(measure), measure).toBe(true)
      }
    }
  })

  it('has an entry for every preflop line tag', () => {
    // Etiquettes de `gr-stats::preflop::step_tag`.
    const tags = ['OSHOVE', 'RFI', 'SQZ', '3B', '4B', '5B+', 'LIMP', 'CALL-OPEN', 'CALL-3B', 'CALL-4B+', 'CHECK', 'F3B', 'F4B', 'FOLD']
    const lineNames = GLOSSARY_TERM_IDS.filter((id) => GLOSSARY_TERMS[id] === 'lines').map(
      (id) => frGlossary.terms[id].name.replace(/ \(ligne\)$/, ''),
    )
    for (const tag of tags) expect(lineNames, tag).toContain(tag)
  })
})
