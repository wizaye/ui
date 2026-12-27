import type { Design } from '@/components/get-code';

export const colors = {Neutral:'979797',Blue:'3b82f6', Violet:'8b5cf6', Rose:'f43f5e', Orange:'f97316', Green:'10b981'};
export const initial: Design = {font:'Geist',accent:colors.Neutral,radius:'12',spacing:'16',chart:'bar'};
export const presets:Record<string,Design> = {
  Default: initial,
  'Violet mist': {...initial,accent:colors.Violet,chart:'area',radius:'18'},
  Graphite: {...initial,spacing:'10',font:'Geist Mono',radius:'0'},
  Forest: {...initial,accent:colors.Green,radius:'6',spacing:'20'},
  Ember: {...initial,accent:colors.Orange,chart:'area',radius:'6'},
};
