import { releases } from '@/lib/source';
import Link from 'next/link';
import { ArrowRight, ArrowUpRight, CircleDot, GitPullRequest, Users, BookOpen } from 'lucide-react';
import { InitCommand } from '@/components/init-command';
import { contributors, maintainer, repository } from '@/lib/community';
import { StudioArt } from '@/components/studio-art';
import { Comparison } from '@/components/comparison';
import { Performance } from '@/components/performance';
import s from '@/components/home.module.css';

export const metadata = { title: 'GPUI UI | Native components for Rust', description: 'Explore GPUI controls, choose a Studio preset and generate a desktop app with editable Rust source.' };

export default async function HomePage() {
  const people = await contributors();
  const latest = releases().find(page => page.data.announcement);
  return (
    <main className={s.page}>
      <header className={s.hero}>
        {latest && <Link className={s.note} href={latest.url}>
          <span>Latest</span>{latest.data.announcement}<ArrowRight size={14}/>
        </Link>}
        <h1>Build native apps with Rust<span>.</span></h1>
        <p>GPUI UI gives you desktop starters, components and themes. Generate a working app and keep the Rust source in your project.</p>
        <div className={s.actions}>
          <Link href="/docs/installation">Get started <ArrowRight size={16}/></Link>
          <Link href="/create">Open Studio</Link>
        </div>
        <InitCommand/>
      </header>
      <section className={s.studio}>
        <div>
          <h2>Design your starting point</h2>
          <p>Pick a palette, pair two fonts and preview the result in Studio. Paste one command into your terminal to create the app with those settings.</p>
          <nav aria-label="Explore">
            <Link href="/create">Customize your app <ArrowRight size={16}/></Link>
            <Link href="/blocks">Browse blocks <ArrowRight size={16}/></Link>
          </nav>
        </div>
        <StudioArt/>
      </section>
      <section className={s.community} id="community">
        <div>
          <h2>Open source community</h2>
          <p>Test a starter on your platform, improve a control or share a new block. GPUI UI is MIT licensed.</p>
          <div className={s.people}>
            {people.map(name=><a href={'https://github.com/'+name} key={name} title={'@'+name}>
              <img width={36} height={36} alt={name===maintainer?'':'@'+name} src={'https://avatars.githubusercontent.com/'+name+'?s=80'}/>
              {name===maintainer && <span>@{name}<small>Maintainer</small></span>}
            </a>)}
          </div>
        </div>
        <nav aria-label="Community">
          <a href={repository+'/blob/main/CONTRIBUTING.md'}><BookOpen/>Contributing guide <ArrowUpRight/></a>
          <a href={repository+'/graphs/contributors'}><Users/>Contributors <ArrowUpRight/></a>
          <a href={repository+'/issues'}><CircleDot/>Issues <ArrowUpRight/></a>
          <a href={repository+'/pulls'}><GitPullRequest/>Pull requests <ArrowUpRight/></a>
        </nav>
      </section>
      <Performance/>
      <Comparison/>
      <footer>
        <Link href="/">GPUI UI</Link>
        <Link href="/docs">Docs</Link><Link href="/components">Components</Link><Link href="/changelog">Changelog</Link>
        <a href={repository}>GitHub <ArrowUpRight size={15}/></a>
      </footer>
    </main>
  );
}
