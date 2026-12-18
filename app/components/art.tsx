import { useId } from "react";

// Original, self-contained illustrations. No third-party images or fonts to fetch.
export const artNames = ["Morning hills", "Open sketchbook", "Small web", "Long lunch", "Borrowed books", "Hand tools", "River walk"];

function Cypress({ x, y, scale = 1 }: { x: number; y: number; scale?: number }) {
  return <g transform={`translate(${x} ${y}) scale(${scale})`}>
    <path d="M0 7c-11-3-13-12-10-25 2-7 5-15 10-25C5-33 8-25 10-18 13-5 10 5 0 7Z" fill="#253d2e"/>
    <path d="M0 17v-48m0 30 5-7m-5 2-5-8" fill="none" stroke="#b2b184" strokeOpacity=".54" strokeWidth=".8"/>
  </g>;
}

export function Art({ variant, className }: { variant: number; className?: string }) {
  const id = useId();
  const palette = ["#e6b98b", "#e9d7b5", "#bac4aa", "#e6af92", "#cbbfac", "#c8ccad", "#d0c4a4"];
  return <svg className={className} viewBox="0 0 600 400" preserveAspectRatio="xMidYMid slice" width="600" height="400" aria-hidden="true" focusable="false">
    <defs>
      <linearGradient id={`${id}-sky`} x2="0" y2="1" gradientUnits="objectBoundingBox">
        <stop stopColor="#dca378"/><stop offset="1" stopColor="#f2d4a0"/>
      </linearGradient>
      <pattern id={`${id}-paper`} width="17" height="17" patternUnits="userSpaceOnUse">
        <path d="M0 3h1m8-1h1m2 6h2m-11 5h1m13 3h1m-9-5h1m-3 5h1" stroke="#4b3b2a" opacity=".21" strokeWidth=".75"/>
        <path d="M5 0h1m9 6h1m-11 4h1m6 4h2" stroke="#fff8e4" opacity=".5" strokeWidth="1"/>
      </pattern>
      <pattern id={`${id}-lines`} width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(51)"><path d="M0 0v8" stroke="#f3d9a8" strokeWidth=".7" opacity=".23"/></pattern>
    </defs>
    <path fill={palette[variant] ?? palette[0]} d="M0 0h600v400H0z"/>
    {variant === 0 && <>
      <path fill={`url(#${id}-sky)`} d="M0 0h600v322H0z"/>
      <circle cx="377" cy="133" r="66" fill="#f7dda4"/>
      <path d="M0 228c68-10 91-75 158-69 45 4 77 44 131 44 58 0 91-37 150-42 61-5 102 36 161 36v203H0Z" fill="#9c9b73"/>
      <path d="M0 240c78-12 118-32 174-27 53 5 89 32 148 24 79-11 133-54 200-53 34 1 54 11 78 19v197H0Z" fill="#7b8967"/>
      <path d="M0 263c83-24 122-13 190 6 75 20 154 33 218-2 56-30 118-51 192-41v174H0Z" fill="#576f51"/>
      <path d="M0 308c81-31 139-22 199-6 53 14 92 32 151 29 85-4 148-57 250-57v126H0Z" fill="#3d5a40"/>
      <path d="M0 345c77-21 118-14 189-1 147 27 224 31 411-26v82H0Z" fill="#294635"/>
      <path d="M387 280c-23 8-44 17-44 25 0 9 39 15 43 23 3 8-23 13-59 21-55 12-91 29-112 51h79c6-11 28-23 60-33 63-20 83-30 76-42-5-10-45-14-57-21-9-6 2-15 14-24Z" fill="#c1ab79"/>
      <path fill={`url(#${id}-lines)`} d="M0 308c81-31 139-22 199-6 53 14 92 32 151 29 85-4 148-57 250-57v126H0Z"/>
      <Cypress x={115} y={329} scale={1.35}/><Cypress x={147} y={332} scale={.91}/><Cypress x={88} y={341} scale={.77}/><Cypress x={514} y={293} scale={.9}/><Cypress x={537} y={294} scale={.62}/>
      <path d="M230 102q7-3 12 3 3-5 9-5m-36 19q5-2 8 2 2-3 6-4m205-30q5-2 8 2 2-3 6-4" stroke="#635d44" strokeWidth="1.6" strokeLinecap="round" fill="none"/>
      <path d="M18 367c36-7 51-6 81-4m-54 15c35-4 64-3 98 0m300-11c43-9 92-20 127-33M468 382c38-9 74-15 107-26" fill="none" stroke="#b5b886" strokeWidth="1" opacity=".5"/>
    </>}
    {variant === 1 && <g transform="rotate(-10 300 200)">
      <path d="M0 319c110-24 184-18 282 1 101 19 245 3 318-20v92H0Z" fill="#d5bb94" opacity=".55"/>
      <rect x="161" y="96" width="280" height="223" rx="8" fill="#51483b"/>
      <path d="M171 99h104q20 0 25 14 7-14 24-14h108v207H317q-11 0-17 8-5-8-19-8H171Z" fill="#f5ebd1" stroke="#786c54" strokeWidth="2"/>
      <path d="M300 111v203" stroke="#9b8a69" strokeWidth="2"/>
      <path d="M182 272q46-14 85-2m-76 9q20-6 53-4m71-117h92m-92 19h77m-77 19h89m-89 19h61m-61 19h85m-85 19h43" stroke="#ab997b" strokeWidth="2" opacity=".73" fill="none"/>
      <g fill="none" stroke="#638064" strokeWidth="2.5" strokeLinecap="round">
        <path d="M227 249c10-21 14-46 6-77m2 38q-27-4-29-24 23 0 29 24Zm3-17q-2-23 19-33 2 23-19 33Zm-1 34q11-24 28-22-5 23-28 22Zm-4-54q-20-10-16-30 21 7 16 30Z"/>
      </g>
      <path d="M460 115h13v181l-6.5 22-6.5-22Z" fill="#ab623d" stroke="#75492d" strokeWidth="2"/><path d="M460 296h13l-6.5 22Z" fill="#efcf9d"/>
    </g>}
    {variant === 2 && <>
      <circle cx="300" cy="200" r="137" fill="#a5b397"/>
      <path d="M119 125h278a11 11 0 0 1 11 11v146a11 11 0 0 1-11 11H119a11 11 0 0 1-11-11V136a11 11 0 0 1 11-11Z" fill="#415849" opacity=".25"/>
      <rect x="119" y="112" width="286" height="168" rx="10" fill="#e9e9cf" stroke="#384d3d" strokeWidth="3"/>
      <path d="M120 144h284" stroke="#384d3d" strokeWidth="3"/>
      <path d="M139 128h1m11 0h1m11 0h1" stroke="#384d3d" strokeWidth="5" strokeLinecap="round"/>
      <rect x="141" y="168" width="92" height="81" rx="3" fill="#cad1ad"/>
      <path d="m150 232 26-35 21 25 12-14 16 24Z" fill="#617c5b"/><circle cx="209" cy="188" r="8" fill="#d49b69"/>
      <path d="M254 178h123m-123 15h97m-97 15h115m-115 15h73m-73 15h84" stroke="#687b5d" strokeWidth="3"/>
      <rect x="354" y="208" width="128" height="85" rx="8" fill="#648262" stroke="#384d3d" strokeWidth="3"/>
      <path d="m372 228 46 32 46-32m-92 48 30-23m62 23-30-23" fill="none" stroke="#e8e1be" strokeWidth="2" strokeLinecap="round"/>
      <path d="M455 135v32m-16-16h32M90 241v25m-12-12h25" stroke="#eeebd0" strokeWidth="2" strokeLinecap="round"/>
    </>}
    {variant === 3 && <>
      <path d="M0 74h600M0 132h600M0 190h600M0 248h600M0 306h600M0 364h600M68 0v400m58-400v400m58-400v400m58-400v400m58-400v400m58-400v400m58-400v400m58-400v400m58-400v400" stroke="#f8d7b6" strokeWidth="8" opacity=".33"/>
      <ellipse cx="294" cy="216" rx="127" ry="116" fill="#ab654c" opacity=".32"/>
      <circle cx="287" cy="203" r="116" fill="#f6e5c4" stroke="#c18564" strokeWidth="3"/>
      <circle cx="287" cy="203" r="96" fill="none" stroke="#bc9b7c" strokeWidth="2"/>
      <path d="M218 211c12-29 34-48 61-48 23-1 26 15 44 21 20 6 27 12 29 26 1 17-16 31-31 34l-84 6c-23 0-27-17-19-39Z" fill="#bc8246" stroke="#86522e" strokeWidth="2"/>
      <path d="M232 212q29-32 58-26m-45 44q30-29 66-32m-35 34q30-22 48-16" stroke="#eed39a" strokeWidth="4" strokeLinecap="round" fill="none"/>
      <circle cx="427" cy="116" r="38" fill="#dbb883" stroke="#8f5840" strokeWidth="2"/><circle cx="427" cy="116" r="30" fill="#925941"/><path d="M464 110q27 2 17 20-6 9-20 5" fill="none" stroke="#8f5840" strokeWidth="5"/>
      <path d="m132 151 7 114m-18-112 3 35q2 15 13 14 12-1 12-15l-2-37m15-2 3 36q1 23-22 29" fill="none" stroke="#765948" strokeWidth="4" strokeLinecap="round"/>
      <path d="M426 230q-14 43-34 61m21-35q-12-10-21-5 7 13 18 12m12-21q6-17 23-18-5 14-23 18" fill="none" stroke="#456947" strokeWidth="3" strokeLinecap="round"/>
    </>}
    {variant > 3 && <>
      <circle cx="302" cy="196" r="137" fill="#f1e2bb" opacity=".52"/>
      {variant === 4 && <g stroke="#574b3e" strokeWidth="3"><path d="M147 246h281v49H147q-24-25 0-49Z" fill="#7b8b68"/><path d="M163 249h257v42H163q-15-20 0-42Z" fill="#f0e2c4"/><path d="M188 200h261q20 20 0 46H188Z" fill="#a76049"/><path d="M192 207h244q15 16 0 32H192Z" fill="#f2e5c7"/><path d="M165 153h254l-15 48H165q-28-24 0-48Z" fill="#5a7363"/><path d="M171 159h240l-12 35H171q-20-19 0-35Z" fill="#e8d8b6"/><path d="M269 209h23v55l-11-10-12 10Z" fill="#c59046"/></g>}
      {variant === 5 && <g transform="rotate(-18 300 200)" stroke="#4d5949" strokeWidth="3"><path d="M139 108h179q33 0 33 31t-33 31H139Z" fill="#aa724d"/><path d="M351 119h99l-20 42h-79Z" fill="#e1e1cc"/><path d="M204 224h181v31H204q-37-15 0-31Z" fill="#9c6647"/><path d="M383 216q37-31 77-10l11 15-39 6-17 16 17 11 37-6q-23 40-68 20l-18-11Z" fill="#697d66"/><path d="M162 132h154m-103 108h152" stroke="#edc691" strokeWidth="2"/></g>}
      {variant === 6 && <g fill="none" strokeLinecap="round"><path d="M44 265c46-50 120-58 184-45s81 20 140-5 121-40 207-29" stroke="#5d887d" strokeWidth="45"/><path d="M44 265c46-50 120-58 184-45s81 20 140-5 121-40 207-29" stroke="#94b1a1" strokeWidth="2"/><path d="M163 365c20-70 33-65 50-97 24-46 10-66-9-110s-7-80 17-114m-73 281c68-16 87-35 141-42s106 2 163 47m-98-259c-21 35-13 74 9 106" stroke="#816e51" strokeWidth="3" strokeDasharray="5 8"/><path d="m372 249 13-12 13 12m-13-10v29m-94-116 13-12 13 12m-13-10v29m158 70 13-12 13 12m-13-10v29" stroke="#557351" strokeWidth="4"/></g>}
    </>}
    <path fill={`url(#${id}-paper)`} d="M0 0h600v400H0z"/>
  </svg>;
}
