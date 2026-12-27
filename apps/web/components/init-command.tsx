'use client';

import { Check, Copy, Terminal } from 'lucide-react';
import { useState } from 'react';
import s from './home.module.css';

const command = 'cargo gpui-ui new';

export function InitCommand() {
  const [feedback, setFeedback] = useState('');
  async function copy() {
    try {
      await navigator.clipboard.writeText(command);
      setFeedback('Copied');
    } catch {
      setFeedback('Select the command to copy it.');
    }
    setTimeout(() => setFeedback(''), 2000);
  }
  return <div className={s.command}>
    <Terminal size={15}/>
    <code>{command}</code>
    <button onClick={copy} title="Copy Cargo command" aria-label="Copy Cargo command">
      {feedback === 'Copied' ? <Check size={14}/> : <Copy size={14}/>}
    </button>
    <span role="status">{feedback}</span>
  </div>;
}
