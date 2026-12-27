'use client';

import { useRef, type ComponentProps } from 'react';

// One highlight per group. Measure on entry only, in scroll-content coordinates.
// The selected button still paints its own surface when the pointer leaves.
export function ChoiceStrip({children,...props}: ComponentProps<'div'>) {
  const marker = useRef<HTMLSpanElement>(null);
  return <div {...props} data-choices=""
    onPointerOver={event=>{
      if (event.pointerType === 'touch' || !matchMedia('(hover:hover)').matches) return;
      const button = (event.target as Element).closest('button');
      const fill = marker.current;
      if (!button || !fill || button.disabled || button.parentElement !== event.currentTarget) return;
      if (event.relatedTarget instanceof Node && button.contains(event.relatedTarget) && fill.style.opacity==='1') return;
      const {offsetWidth:w,offsetHeight:h,offsetLeft:x,offsetTop:y} = button;
      const next = `translate(${x}px,${y}px)`;
      if (fill.style.opacity === '1' && fill.style.transform !== next && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
        // FLIP retains a continuous highlight even across unequal labels.
        const prev = fill.getBoundingClientRect();
        const dest = button.getBoundingClientRect();
        fill.getAnimations().forEach(animation=>animation.cancel());
        fill.animate([
          {transform:next+' translate('+(prev.left-dest.left)+'px,'+(prev.top-dest.top)+'px) scale('+prev.width/w+','+prev.height/h+')'},
          {transform:next}
        ], {duration:160,easing:getComputedStyle(fill).getPropertyValue('--ui-response').trim() || 'ease-out'});
      }
      Object.assign(fill.style,{width:w+'px',height:h+'px',transform:next,opacity:'1'});
    }}
    onPointerLeave={()=>{if(marker.current) marker.current.style.opacity='0';}}
    onScroll={()=>{if(marker.current) marker.current.style.opacity='0';}}>
    <span ref={marker} aria-hidden="true" data-glide=""/>
    {children}
  </div>;
}
