import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { createMemoryHistory, createRouter, RouterProvider } from '@tanstack/react-router'
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import { routeTree } from '@/routeTree.gen'

vi.mock('@/lib/api', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/lib/api')>()),
  getTournamentDetail: vi.fn().mockResolvedValue(null),
  getTournamentsList: vi.fn().mockResolvedValue([]),
}))

/** M8-9 (16/12) : `/tournaments/$tournamentId` est une route enfant de
 * `/tournaments` ; sans `<Outlet />` dans la route parente, le clic sur un
 * tournoi changeait l'URL mais laissait la liste affichee (meme bug que le
 * Replayer en M7-3). */
describe('tournament detail route', () => {
  afterEach(cleanup)

  it('renders the detail screen, not the list, at /tournaments/$tournamentId', async () => {
    const router = createRouter({
      routeTree,
      history: createMemoryHistory({ initialEntries: ['/tournaments/42'] }),
    })
    render(
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    )

    // Ecran charge a la demande (code splitting) : delai plus large que le
    // 1 s par defaut, depasse quand toute la suite tourne en parallele.
    expect(
      await screen.findByText('Tournoi introuvable.', undefined, { timeout: 5000 }),
    ).toBeInTheDocument()
  })
})
