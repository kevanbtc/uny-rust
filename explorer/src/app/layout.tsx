import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Unykorn Explorer | Energy L1",
  description: "Enterprise-grade blockchain explorer with global compliance monitoring",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="antialiased">{children}</body>
    </html>
  );
}
