interface StatusCardProps {
  title: string;
  value: string | number;
  subtitle: string;
  icon: string;
  trend?: string;
  glow?: boolean;
}

export default function StatusCard({ title, value, subtitle, icon, trend, glow }: StatusCardProps) {
  return (
    <div className={`bg-unykorn-gray rounded-2xl border p-6 transition-all hover:scale-105 ${
      glow ? 'border-unykorn-blue glow-blue' : 'border-gray-700'
    }`}>
      <div className="flex items-start justify-between mb-4">
        <span className="text-3xl">{icon}</span>
        {trend && (
          <span className="text-xs px-2 py-1 bg-green-500/20 text-green-400 rounded-full">
            {trend}
          </span>
        )}
      </div>
      <div className="space-y-1">
        <p className="text-gray-400 text-sm font-medium">{title}</p>
        <p className="text-3xl font-bold text-white">{value}</p>
        <p className="text-xs text-gray-500">{subtitle}</p>
      </div>
    </div>
  );
}
