import s from './home.module.css';

export function StudioArt() {
  return (
    <svg className={s.art} viewBox="0 0 460 282" aria-hidden="true" fill="var(--tile)" stroke="currentColor" strokeWidth="2.4" strokeLinejoin="round" strokeLinecap="round">
      <defs>
        <pattern id="hatch" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(35)">
          <path d="M0 0V5" strokeWidth="2"/>
        </pattern>
      </defs>
      <ellipse cx="234" cy="250" rx="142" ry="10" stroke="none" fill="url(#hatch)"/>
      <g transform="rotate(-7 224 115)">
        <rect x="111" y="34" width="228" height="147" rx="12" fill="currentColor"/>
        <rect x="106" y="28" width="228" height="147" rx="12"/>
        <path d="M106 53H334M158 54V175"/>
        {[121,132,143].map(x => <circle key={x} cx={x} cy="41" r="2.5" fill="currentColor" stroke="none"/>)}
        <path d="M118 70H145M118 84H135M118 98H142M118 112H129" strokeWidth="4"/>
        <path d="M173 70H228M173 80H199" strokeWidth="5"/>
        <path d="M174 145V129L203 110L234 118L268 86L297 94L317 74V145Z" fill="url(#hatch)" stroke="none"/>
        <path d="M174 129L203 110L234 118L268 86L297 94L317 74" fill="none" stroke="var(--blue)" strokeWidth="5"/>
        <circle cx="268" cy="86" r="5"/>
      </g>
      <g fill="#ff673d" stroke="#241c1a" strokeWidth="3">
        <path d="M185 217Q134 212 108 172L118 166Q151 192 186 191M294 213Q342 206 360 156L349 153Q330 187 287 185"/>
        <path d="M123 181C76 197 44 151 71 116L87 147L106 113Q134 134 111 161Z"/>
        <path d="M342 165Q329 122 359 104L370 135L393 108Q411 162 359 166Z"/>
        <path d="M187 204Q141 210 139 246L172 221Q152 238 162 256L203 223M279 201Q325 206 331 243L296 219Q317 238 308 253L265 223"/>
        <path d="M166 213L156 186L182 191Q196 163 231 164Q267 161 286 186L309 179L300 208Q291 243 237 243Q185 246 166 213Z"/>
        <path d="M214 215Q231 232 248 213" fill="none"/>
        {[207,251].map(x => <g key={x}>
          <ellipse cx={x} cy="181" rx="14" ry="20" fill="#fffaf3"/>
          <ellipse cx={x+4} cy="177" rx="5" ry="9" fill="#241c1a"/>
        </g>)}
        <path d="M184 208L190 202M193 209L198 204M268 204L273 198M276 205L281 199" strokeWidth="2"/>
      </g>
      <path d="M63 80L81 91M84 62L91 82M391 66L374 79M369 48L362 69M49 206L54 220L68 225L54 229L49 244L44 229L30 225L44 220Z" fill="none"/>
      <g transform="translate(302 82) rotate(-9)">
        <path d="M0 0L48 29L28 33L37 55L24 60L15 37L0 51Z" fill="currentColor"/>
        <path d="M0 0L41 26L23 29L32 51L23 55L14 33L0 46Z"/>
      </g>
    </svg>
  );
}
