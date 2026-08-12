import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'FOMO.fun - Community Memecoin Launchpad',
  description: 'Launch your own token with a bonding curve. Zero launch fees, automated buyback-and-burn.',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
