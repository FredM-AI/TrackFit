import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import type { TournamentListRowPayload } from '@/bindings'
import { VirtualTable, type VirtualTableColumn } from '@/components/VirtualTable'
import { getTournamentsList } from '@/lib/api'
import { resolveDateRange, useFilterStore } from '@/lib/filters'
import { formatBbDelta, formatCentsAmount, formatCentsDelta, formatCount, formatDate, formatDurationMs } from '@/lib/format'

const ROW_HEIGHT_PX = 32

function formatLabel(row: TournamentListRowPayload, t: (key: string) => string): string {
  if (row.is_freeroll) return t('tournaments.format.freeroll')
  return row.is_ko ? t('tournaments.format.ko') : t('tournaments.format.regular')
}

function statusLabel(status: string, t: (key: string) => string): string {
  switch (status) {
    case 'COMPLETE':
      return t('tournaments.status.complete')
    case 'INCOMPLETE':
      return t('tournaments.status.incomplete')
    default:
      return t('tournaments.status.provisional')
  }
}

interface TournamentsTableProps {
  rows: TournamentListRowPayload[]
}

/** M9-6 : `VirtualTable` (un seul conteneur qui defile, en-tete colle). Le
 * nom du tournoi prend la largeur restante ; les chiffres gardent la leur. */
function TournamentsTable({ rows }: TournamentsTableProps) {
  const { t } = useTranslation()

  const columns: VirtualTableColumn[] = [
    { key: 'date', header: t('tournaments.columns.date'), width: '140px' },
    { key: 'name', header: t('tournaments.columns.name'), width: 'minmax(200px, 1fr)' },
    { key: 'format', header: t('tournaments.columns.format'), width: '90px' },
    { key: 'buyin', header: t('tournaments.columns.buyin'), width: '110px', align: 'right' },
    { key: 'ticket', header: t('tournaments.columns.ticket'), width: '70px' },
    { key: 'entries', header: t('tournaments.columns.entries'), width: '70px', align: 'right' },
    { key: 'entrants', header: t('tournaments.columns.entrants'), width: '70px', align: 'right' },
    { key: 'place', header: t('tournaments.columns.place'), width: '60px', align: 'right' },
    { key: 'prize', header: t('tournaments.columns.prize'), width: '90px', align: 'right' },
    { key: 'bounty', header: t('tournaments.columns.bounty'), width: '80px', align: 'right' },
    { key: 'tickets', header: t('tournaments.columns.ticketsWon'), width: '70px', align: 'right' },
    { key: 'profit', header: t('tournaments.columns.profit'), width: '90px', align: 'right' },
    { key: 'hands', header: t('tournaments.columns.hands'), width: '70px', align: 'right' },
    { key: 'duration', header: t('tournaments.columns.duration'), width: '70px', align: 'right' },
    { key: 'evDiff', header: t('tournaments.columns.evDiff'), width: '80px', align: 'right' },
    { key: 'status', header: t('tournaments.columns.status'), width: '100px' },
  ]

  return (
    <VirtualTable
      columns={columns}
      rowCount={rows.length}
      rowHeight={ROW_HEIGHT_PX}
      getRowKey={(index) => rows[index]?.tournament_id ?? index}
      renderRow={(index, rowProps) => {
        const row = rows[index]
        if (!row) return null
        return (
          <Link
            to="/tournaments/$tournamentId"
            params={{ tournamentId: String(row.tournament_id) }}
            {...rowProps}
          >
            <div className="truncate">{formatDate(row.started_at)}</div>
            <div className="truncate">{row.name}</div>
            <div className="truncate">{formatLabel(row, t)}</div>
            <div className="text-right">
              {formatCentsAmount(row.buyin_prize_cents + row.buyin_bounty_cents + row.buyin_fee_cents)}
            </div>
            <div>{row.paid_with_ticket ? t('tournaments.yes') : t('tournaments.no')}</div>
            <div className="text-right">{formatCount(row.entries_count)}</div>
            <div className="text-right">{formatCount(row.entrants)}</div>
            <div className="text-right">{formatCount(row.finish_position)}</div>
            <div className="text-right">{formatCentsAmount(row.prize_cents)}</div>
            <div className="text-right">{formatCentsAmount(row.bounty_cents)}</div>
            <div className="text-right">{formatCentsAmount(row.tickets_won_value_cents)}</div>
            <div className="text-right">{formatCentsDelta(row.profit_cents)}</div>
            <div className="text-right">{formatCount(row.hands_played)}</div>
            <div className="text-right">{formatDurationMs(row.played_seconds * 1000)}</div>
            <div className="text-right">{formatBbDelta(row.ev_diff_bb)}</div>
            <div className="truncate">{statusLabel(row.status, t)}</div>
          </Link>
        )
      }}
    />
  )
}

/** Ecran Tournois (M6-4, phase 1, PRD §13.3) : liste virtualisee en lecture
 * seule (colonnes PRD), tout l'historique du profil Hero actif — pas de
 * filtrable par periode depuis M6-1. L'edition des metadonnees (via
 * ticket, vitesse, valeur du ticket gagne) est differee a la V2 (decision
 * de Frederic, 30/09) : cette liste est en lecture seule. */
export function Tournaments() {
  const { t } = useTranslation()

  const range = useFilterStore((s) => s.perScreen.tournaments)

  const listQuery = useQuery({
    queryKey: ['tournaments', 'list', range],
    queryFn: () => getTournamentsList(resolveDateRange(range, Date.now())),
  })

  const rows = listQuery.data ?? []

  return (
    <div className="flex h-full flex-col gap-3 p-6">
      <h1 className="text-sm font-medium">{t('nav.tournaments')}</h1>
      {rows.length > 0 ? (
        <TournamentsTable rows={rows} />
      ) : (
        <p className="text-xs text-[var(--color-text-secondary)]">{t('tournaments.empty')}</p>
      )}
    </div>
  )
}
