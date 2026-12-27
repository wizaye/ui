import { createMDX } from 'fumadocs-mdx/next';

const withMDX = createMDX();

/** @type {import('next').NextConfig} */
const config = {
  ...(process.env.GPUI_DEV_PRESETS ? {
    async rewrites() {
      return [{source:'/api/presets/:path*', destination:process.env.GPUI_DEV_PRESETS + '/api/presets/:path*'}];
    },
  } : {output:'export'}),
  reactStrictMode: true,
};

export default withMDX(config);
