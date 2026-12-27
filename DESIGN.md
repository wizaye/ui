# GPUI UI design

## Brief

A Rust developer should be able to inspect a control, try a design and take it into Cargo. Keep Next.js and Fumadocs for the existing docs, URL structure and static pages. Rust owns native previews. Load WebAssembly previews only on pages where visitors can use them. Keep the benchmark below the product.

## System

Geist and Geist Mono are local. Use 14/20 for controls, 16/24 for body, fluid 32–48 for sections and 46–84 for display. Paper #ffffff, ink #171717, secondary #595959, line #e5e5e5 and focus #1769eb. Use Fumadocs semantic tokens in both themes. Keep controls at 8px corners and compute inset surfaces from padding plus border. Use one responsive column below 850px. Align the wider grid to a 1160px measure, with 24–64px gutters. Fast, moderate and slow responses use 80, 160 and 240ms. Presses settle sooner than panels. Respect reduced motion.

## Homepage

Lead with the app, the setup command and direct links to installation and Studio. Pair the Studio link with an uncaptioned illustration that remains legible in both themes. Keep the searchable catalog on its own route.

Follow with the maintainer and contribution paths. Show speed and memory measurements by workload, with sources and limitations. Compare libraries and runtimes separately, giving each a concrete use case and a maintenance tradeoff. Stack each row with its column labels on narrow screens.

## Terminal

Ask one question at a time and leave confirmed answers visible. Offer only features supported by the chosen template. Show a loader only during work. End with commands the user can run from their current directory.
