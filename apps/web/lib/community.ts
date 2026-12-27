export const repository = 'https://github.com/wizaye/ui';
export const maintainer = 'wizaye';

// Static exports need no client requests, tokens or GitHub availability.
// Refresh on hosted builds only. The full list always links back to GitHub.
export async function contributors(): Promise<string[]> {
  const names = new Set([maintainer]);
  if (process.env.VERCEL === '1' || process.env.CI === 'true') {
    try {
      const response = await fetch('https://api.github.com/repos/wizaye/ui/contributors?per_page=24', {
        cache:'force-cache', signal:AbortSignal.timeout(3000),
      });
      if (response.ok) {
        for (const user of await response.json()) {
          if (user?.type === 'User' && typeof user.login === 'string' && /^[a-z0-9-]+$/i.test(user.login)) names.add(user.login);
        }
      }
    } catch {
      // Keep the maintainer and contributor directory even if rate limited.
    }
  }
  return [...names].slice(0,8);
}
