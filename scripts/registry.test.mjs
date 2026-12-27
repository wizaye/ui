import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { loadRegistry, publish } from './registry.mjs';

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'gpui-ui-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  for (const group of ['components', 'primitives']) mkdirSync(join(dir, group));
  function add(name, dependencies = [], group = 'primitives') {
    const path = join(dir, group, name);
    mkdirSync(path, { recursive: true });
    writeFileSync(join(path, 'registry.json'), JSON.stringify({
      title: name, description: name, registryDependencies: dependencies,
    }));
    writeFileSync(join(path, name + '.rs'), 'pub fn ' + name + '() {}');
    if (group === 'components') writeFileSync(join(path, 'example.rs'), 'pub struct View;');
  }
  return { dir, add };
}

test('publishes the same source for docs, downloads and shared dependencies', t => {
  const { dir, add } = fixture(t);
  add('base');
  add('first', ['base']);
  add('second', ['base']);
  add('demo', ['first', 'second'], 'components');
  publish(loadRegistry(dir), dir);
  const page = readFileSync(join(dir, 'content/docs/components/demo.mdx'), 'utf8');
  const json = JSON.parse(readFileSync(join(dir, 'public/r/demo.json')));
  assert.deepEqual(json.files.map(f => f.path), [
    'src/primitives/base.rs', 'src/primitives/first.rs', 'src/primitives/second.rs', 'src/components/demo.rs',
  ]);
  const [automatic, manual] = page.split('<Tab value="Manual">');
  assert.ok(automatic.includes('<Tab value="CLI">'));
  assert.ok(automatic.includes('gpui-ui add demo'));
  assert.ok(manual.includes('cargo add gpui@0.3'));
  for (const file of json.files) {
    assert.ok(manual.includes(file.path));
    assert.ok(manual.includes(file.content));
    assert.ok(!automatic.includes(file.content));
  }
  const primitive = readFileSync(join(dir, 'content/docs/primitives/base.mdx'), 'utf8');
  assert.ok(primitive.includes('gpui-ui add base'));
  assert.ok(!primitive.includes('pub mod components;'));
  assert.ok(page.includes(json.example));
  assert.ok(page.includes('<ComponentPreview name="demo"'));
  rmSync(join(dir, 'components/demo'), { recursive: true });
  publish(loadRegistry(dir), dir);
  assert.equal(existsSync(join(dir, 'public/r/demo.json')), false);
  assert.equal(existsSync(join(dir, 'content/docs/components/demo.mdx')), false);
});

test('rejects missing, cyclic and duplicate dependencies by name', t => {
  const { dir, add } = fixture(t);
  add('a', ['b']);
  assert.throws(() => loadRegistry(dir), /missing registry dependency b/);
  add('b', ['a']);
  assert.throws(() => loadRegistry(dir), /cycle/);
  add('a', [], 'components');
  assert.throws(() => loadRegistry(dir), /duplicate registry name/);
});

test('component guides separate installation, usage and the full example', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  for (const item of items.filter(i => i.type === 'component')) {
    const route = item.section === 'ai' ? 'ai/' + item.name.slice(3)
      : item.section === 'blocks' ? 'blocks/' + item.name.slice(6) : item.name === 'theme_toggle' ? 'theming' : 'components/' + item.name;
    const page = readFileSync(join(dir, 'content/docs', route + '.mdx'), 'utf8');
    const [install, usage] = page.split('## Usage');
    assert.match(install, /## Installation\s+<Tabs className="install-tabs"/);
    assert.match(install, /<Tab value="CLI">\s+<div className="install-command">\s+```sh\ngpui-ui add /);
    assert.ok(install.endsWith('</Tabs>\n\n'));
    assert.ok(item.usage.length);
    for (const snippet of item.usage) assert.ok(usage.includes(snippet));
    const preview = install.split('## Installation')[0];
    assert.ok(usage.includes('## API reference'));
    if (item.section === 'blocks') {
      assert.ok(preview.includes('<BlockViewer '));
      const data = JSON.parse(readFileSync(join(dir, 'public/r', item.name + '.json')));
      assert.equal(data.example, item.example);
    } else {
      assert.ok(preview.includes(item.example.trim()));
      assert.ok(preview.includes('<ExpandableCode>'));
      assert.equal(page.split(item.example.trim()).length, 2);
    }
  }
  assert.deepEqual(items.find(i => i.name === 'button').files.map(f => f.path),
    ['src/primitives/theme.rs', 'src/primitives/motion.rs', 'src/components/button.rs']);
});

test('button sections pair a preview with its actual Rust expression in order', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  const button = items.find(item => item.name === 'button');
  const page = readFileSync(join(dir, 'content/docs/components/button.mdx'), 'utf8');
  assert.deepEqual(button.demos.map(d => d.id), [
    'size', 'primary', 'outline', 'secondary', 'ghost', 'destructive', 'link',
    'icon', 'with_icon', 'rounded', 'spinner', 'button_group', 'as_link', 'rtl', 'disabled', 'counter',
  ]);
  assert.match(button.example, /icon_only\(arrow_up\(\)\)/);
  assert.doesNotMatch(button.example, /count|Press any button/);
  let previous = page.indexOf('## Usage');
  for (const demo of button.demos) {
    const index = page.indexOf('## ' + demo.title + '\n');
    assert.ok(index > previous);
    previous = index;
    const section = page.slice(index).split('\n## ')[0];
    assert.ok(section.includes(`<ComponentPreview name="button/${demo.id}"`));
    assert.ok(section.includes('<ExpandableCode>'));
    assert.ok(section.includes('```rust'));
    assert.ok(section.includes(demo.source.trim()));
  }
  assert.ok(previous < page.indexOf('## API reference'));
});

test('invalid demo paths and duplicates are rejected', t => {
  const { dir, add } = fixture(t);
  add('sample', [], 'components');
  const folder = join(dir, 'components/sample');
  const path = join(folder, 'registry.json');
  const metadata = JSON.parse(readFileSync(path));
  const demo = { title: 'Size', description: 'Compare sizes', id: '../sample' };
  writeFileSync(path, JSON.stringify({ ...metadata, demos: [demo] }));
  assert.throws(() => loadRegistry(dir), /Invalid or duplicate demo/);
  demo.id = 'size';
  mkdirSync(join(folder, 'demos'));
  writeFileSync(join(folder, 'demos/size.rs'), 'gpui::div()');
  writeFileSync(path, JSON.stringify({ ...metadata, demos: [demo, demo] }));
  assert.throws(() => loadRegistry(dir), /duplicate demo/);
});

test('accordion guides reserve space for expanded panels without installing demo files', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  const accordion = items.find(item => item.name === 'accordion');
  const page = readFileSync(join(dir, 'content/docs/components/accordion.mdx'), 'utf8');
  assert.deepEqual(accordion.files.map(f => f.path),
    ['src/primitives/theme.rs', 'src/primitives/motion.rs', 'src/components/accordion.rs']);
  assert.match(page, /name="accordion" version="local" height=\{300\}/);
  assert.ok(page.includes('## Composition'));
  assert.deepEqual(accordion.demos.map(d => d.id),
    ['single', 'multiple', 'disabled', 'borders', 'card', 'rtl', 'default_open']);
  for (const demo of accordion.demos) {
    assert.ok(page.includes(`name="accordion/${demo.id}" version="local" compact height={${demo.previewHeight}}`));
    assert.ok(page.includes(demo.source.trim()));
  }
});

test('Calendar publishes its Cargo dependency in JSON and manual setup', t => {
  const { dir } = fixture(t);
  publish(loadRegistry(), dir);
  const item = JSON.parse(readFileSync(join(dir, 'public/r/calendar.json')));
  assert.deepEqual(item.dependencies, { gpui: '0.3', chrono: '0.4.46' });
  const page = readFileSync(join(dir, 'content/docs/components/calendar.mdx'), 'utf8');
  assert.ok(page.includes('cargo add gpui@0.3 chrono@0.4.46'));
  const calendar = loadRegistry().find(item => item.name === 'calendar');
  assert.deepEqual(calendar.demos.map(d => d.id), [
    'single', 'range', 'caption', 'presets', 'time', 'booked', 'custom_days', 'week_numbers',
    'default_selected', 'disabled_dates', 'date_constraints', 'monday_first', 'outside_days', 'rtl',
  ]);
  for (const demo of calendar.demos) {
    assert.ok(page.includes(`<ComponentPreview name="calendar/${demo.id}"`));
    assert.ok(page.includes(demo.source.trim()));
  }
});

test('theming replaces the component page and installs the shared switch', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  const guide = readFileSync(join(dir, 'content/docs/theming.mdx'), 'utf8');
  assert.ok(guide.includes('## Theme toggle'));
  assert.ok(guide.includes('gpui-ui add theme_toggle'));
  assert.ok(guide.includes('<ComponentPreview name="theme_toggle"'));
  assert.equal(existsSync(join(dir, 'content/docs/components/theme_toggle.mdx')), false);
  const toggle = JSON.parse(readFileSync(join(dir, 'public/r/theme_toggle.json')));
  assert.deepEqual(toggle.files.map(file => file.path), [
    'src/primitives/theme.rs', 'src/primitives/motion.rs',
    'src/components/switch.rs', 'src/components/theme_toggle.rs',
  ]);
  for (const name of ['switch', 'checkbox', 'progress']) {
    const page = readFileSync(join(dir, 'content/docs/components', name + '.mdx'), 'utf8');
    assert.ok(page.includes('gpui-ui add ' + name));
    assert.ok(page.includes('/docs/installation#install-the-cli'));
  }
});

test('Badge publishes its shared primitives and all six runnable examples', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  const badge = items.find(item => item.name === 'badge');
  assert.deepEqual(badge.files.map(file => file.path),
    ['src/primitives/theme.rs', 'src/primitives/motion.rs', 'src/components/badge.rs']);
  assert.deepEqual(badge.demos.map(demo => demo.id),
    ['variants', 'with_icon', 'spinner', 'link', 'custom_colors', 'rtl']);
  const page = readFileSync(join(dir, 'content/docs/components/badge.mdx'), 'utf8');
  for (const demo of badge.demos) {
    assert.ok(page.includes(`<ComponentPreview name="badge/${demo.id}"`));
    assert.ok(page.includes(demo.source.trim()));
  }
});

test('RTL previews use Arabic labels and the bundled Arabic font', () => {
  const items = loadRegistry();
  for (const name of ['accordion', 'badge', 'button', 'calendar']) {
    const { source } = items.find(item => item.name === name).demos.find(d => d.id === 'rtl');
    assert.match(source, /\p{Script=Arabic}|\.arabic\(\)/u);
    assert.doesNotMatch(source, /\p{Script=Hebrew}/u);
    assert.match(source, /font_family\("Noto Sans Arabic"\)/);
  }
});

test('AI patterns have distinct install names, previews and navigation', t => {
  const { dir } = fixture(t);
  const registry = loadRegistry();
  publish(registry, dir);
  const patterns = registry.filter(item => item.section === 'ai');
  const meta = JSON.parse(readFileSync(new URL('../apps/web/content/docs/ai/meta.json', import.meta.url)));
  assert.deepEqual(meta.pages.filter(slug => slug !== 'index').sort(),
    patterns.map(item => item.name.slice(3)).sort());
  for (const { name } of patterns) {
    const mdx = readFileSync(join(dir, 'content/docs/ai', name.slice(3) + '.mdx'), 'utf8');
    assert.ok(mdx.includes(`<ComponentPreview name="${name}"`));
    assert.ok(mdx.includes('gpui-ui add ' + name));
    assert.ok(!existsSync(join(dir, 'content/docs/components', name + '.mdx')));
  }
  assert.ok(existsSync(join(dir, 'content/docs/components/message.mdx')));
  assert.ok(existsSync(join(dir, 'content/docs/ai/message.mdx')));
  const chat = registry.find(item => item.name === 'ai_chat');
  assert.ok(chat.files.some(file => file.path === 'src/components/message.rs'));
  assert.equal(registry.find(item => item.name === 'date_picker').dependencies.chrono,
    registry.find(item => item.name === 'calendar').dependencies.chrono);
});

test('blocks have separate docs and install all supporting controls', t => {
  const { dir } = fixture(t);
  const items = loadRegistry();
  publish(items, dir);
  const meta = JSON.parse(readFileSync(new URL('../apps/web/content/docs/blocks/meta.json', import.meta.url)));
  const names = items.filter(item => item.section === 'blocks').map(item => item.name.slice(6));
  assert.deepEqual(meta.pages.slice().sort(), names.sort());
  for (const slug of names) {
    const page = readFileSync(join(dir, 'content/docs/blocks', slug + '.mdx'), 'utf8');
    assert.ok(page.includes(`gpui-ui add block_${slug}`));
    assert.ok(page.includes(`<BlockViewer name="block_${slug}"`));
  }
  const files = items.find(item => item.name === 'block_workspace').files.map(file => file.path);
  for (const name of ['block_project_summary', 'block_task_list', 'button', 'checkbox'])
    assert.ok(files.includes(`src/components/${name}.rs`));
});
