'use client';

import { useState, type ReactNode } from 'react';

export function ExpandableCode({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(false);

  return (
    <div className="example-source not-prose">
      <div inert={!open} tabIndex={-1}>
        {children}
      </div>
      {!open && (
        <div className="source-action">
          <button type="button" onClick={() => setOpen(true)}>View Code</button>
        </div>
      )}
    </div>
  );
}
