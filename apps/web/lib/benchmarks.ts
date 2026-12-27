// LegendApp, September 2026. First visible content in milliseconds and
// settled physical footprint in MiB. Cap reports CPU instead of launch time.
export type Result = [framework: string, timeOrCpu: number, memory: number];
export const workloads: Record<string, Result[]> = {
  'Chat history': [
    ['GPUI', 360.6, 61.8],
    ['Tauri', 609, 139.7],
    ['Electron', 1185.8, 259],
    ['Flutter', 1209, 105.4],
    ['React Native', 409.6, 55.5],
    ['AppKit', 344.3, 43.6],
  ],
  'Hello world': [
    ['GPUI', 226.5, 56.3],
    ['Tauri', 409.8, 73],
    ['Electron', 344.5, 83.4],
    ['Flutter', 259.2, 55],
    ['React Native', 227.6, 23.3],
    ['AppKit', 193.4, 15.5],
  ],
  'Video playback': [
    ['GPUI', 17.5, 440],
    ['Tauri', 76.6, 3724],
    ['Electron', 53.2, 1035],
  ],
};
