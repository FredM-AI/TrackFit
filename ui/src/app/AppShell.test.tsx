import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { createRouter, RouterProvider } from '@tanstack/react-router'
import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import '@/lib/i18n'
import { routeTree } from '@/routeTree.gen'

describe('AppShell', () => {
  it('renders the home screen with the sidebar navigation', async () => {
    const router = createRouter({ routeTree })
    const queryClient = new QueryClient()
    render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    )

    expect(await screen.findAllByText('Graphite')).not.toHaveLength(0)
    expect(await screen.findByText('Résultats')).toBeInTheDocument()
    expect(await screen.findByText('Replayer')).toBeInTheDocument()
    // M8-11 : l'ecran Leaks (V2) n'est pas propose dans le menu de la v1.0.
    expect(screen.queryByText('Leaks')).not.toBeInTheDocument()
  })
})
