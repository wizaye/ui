'use client';

import { useState } from 'react';
import { ArrowUpRight } from 'lucide-react';
import { ChoiceStrip } from './choice-strip';
import s from './home.module.css';

const groups = [
  {
    name: 'GPUI libraries',
    columns: ['Project', 'What you install', 'How you customize it', 'Choose it for'],
    rows: [
      ['GPUI UI', '/docs/installation', 'Rust modules generated directly on GPUI', 'Apply Studio themes separately. Merge component updates yourself.', 'A themed single-window app, multi-window app or dashboard with editable source.'],
      ['GPUI Kit', 'https://github.com/longbridge/gpui-kit', 'A shared component crate', 'Use the library APIs and upgrade through Cargo.', 'An integrated set of desktop controls, including dockable panels.'],
      ['hyuskui', 'https://github.com/hyuskui/ui', 'Components copied by cargo-hyuskui', 'Edit the Rust files and merge upstream changes yourself.', 'Source ownership with workflows for iOS and Android too.'],
      ['gpuicn', 'https://github.com/karyalabs/gpuicn', 'A library or copied components built on GPUI Kit', 'Use the crate API or edit the copied source.', 'A project already using GPUI Kit that needs styled controls.'],
      ['GPUI alone', 'https://gpui.rs/docs', 'The GPUI framework', 'Build and maintain your controls from the primitives.', 'Custom rendering and interaction patterns throughout the app.'],
    ],
  },
  {
    name: 'Desktop frameworks',
    columns: ['Framework', 'UI stack', 'What to plan for', 'Choose it for'],
    rows: [
      ['GPUI', 'https://gpui.rs/docs', 'Rust views rendered on the GPU', 'Port web layouts and interactions to Rust.', 'Editors and desktop tools where you control drawing and input.'],
      ['Tauri', 'https://v2.tauri.app/reference/webview-versions/', 'Web frontend and Rust backend', 'Test against the system webview on each OS.', 'Reusing a web UI while keeping the browser engine out of the installer.'],
      ['Electron', 'https://www.electronjs.org/docs/latest/tutorial/process-model', 'Chromium and Node.js', 'Ship the browser and budget memory for renderer processes.', 'A consistent Chromium version and access to the Node ecosystem.'],
      ['Flutter', 'https://docs.flutter.dev/resources/architectural-overview', 'Dart widgets and the Flutter engine', 'Maintain a Dart UI and integrate native services through plugins or bindings.', 'Sharing widgets across desktop and mobile.'],
      ['Iced', 'https://github.com/iced-rs/iced', 'Rust widgets and an Elm-style update loop', 'Model interactions as messages and state updates.', 'A reactive Rust app with centralized state transitions.'],
    ],
  },
];

export function Comparison() {
  const [index, select] = useState(0);
  const { rows, columns, name } = groups[index];
  return (
    <section className={s.compare} id="compare">
      <header>
        <h2>Compare your options</h2>
        <ChoiceStrip role="group" aria-label="Comparison">
          {groups.map((group, i) => (
            <button key={group.name} aria-pressed={index === i} onClick={() => select(i)}>
              {group.name}
            </button>
          ))}
        </ChoiceStrip>
      </header>
      <table aria-label={name}>
        <thead><tr>{columns.map(column => <th scope="col" key={column}>{column}</th>)}</tr></thead>
        <tbody>
          {rows.map(([title, url, ...cells]) => (
            <tr key={title}>
              <th scope="row"><a href={url}>{title}<ArrowUpRight size={14}/></a></th>
              {cells.map((cell, i) => <td key={columns[i+1]}><span aria-hidden="true">{columns[i+1]}</span>{cell}</td>)}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
