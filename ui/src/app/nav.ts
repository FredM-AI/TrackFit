import {
  BookOpen,
  FileBarChart,
  Home,
  type LucideIcon,
  Play,
  Rows3,
  ScrollText,
  Settings,
  TrendingUp,
  Trophy,
} from 'lucide-react'

export interface NavItem {
  to: string
  labelKey: string
  icon: LucideIcon
}

/** M8-11 (16/12) : l'ecran Leaks (M7-2) est differe en V2 ; son entree est
 * retiree du menu en v1.0 (la route `/leaks` reste dans le code). */
export const navItems: NavItem[] = [
  { to: '/', labelKey: 'nav.home', icon: Home },
  { to: '/results', labelKey: 'nav.results', icon: TrendingUp },
  { to: '/tournaments', labelKey: 'nav.tournaments', icon: Trophy },
  { to: '/hands', labelKey: 'nav.hands', icon: Rows3 },
  { to: '/reports', labelKey: 'nav.reports', icon: FileBarChart },
  { to: '/replayer', labelKey: 'nav.replayer', icon: Play },
  { to: '/logs', labelKey: 'nav.logs', icon: ScrollText },
  { to: '/glossary', labelKey: 'nav.glossary', icon: BookOpen },
  { to: '/settings', labelKey: 'nav.settings', icon: Settings },
]
