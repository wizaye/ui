import { redirect } from 'next/navigation';

// Keep existing links to the original component guide working.
export default function ThemeToggleRedirect() {
  redirect('/docs/theming#theme-toggle');
}
