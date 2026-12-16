import { createFileRoute, Outlet } from '@tanstack/react-router'

/** M8-9 : route de mise en page de `/tournaments` — la liste est la route
 * index (`tournaments.index.tsx`), le detail la route enfant
 * `tournaments.$tournamentId.tsx`. Sans cet `<Outlet />`, le detail ne
 * s'affichait jamais (meme correctif que le Replayer, M7-3). */
export const Route = createFileRoute('/tournaments')({
  component: Outlet,
})
