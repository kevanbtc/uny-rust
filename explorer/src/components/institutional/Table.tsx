import React from 'react';

interface Column {
  header: string;
  accessor: string;
  width?: string;
  align?: 'left' | 'center' | 'right';
  render?: (value: any, row: any) => React.ReactNode;
}

interface TableProps {
  columns: Column[];
  data: any[];
  loading?: boolean;
  emptyMessage?: string;
  hover?: boolean;
}

/**
 * Table — Institutional Data Display
 * For validators, blocks, identities, transactions, vaults
 */
export const Table: React.FC<TableProps> = ({
  columns,
  data,
  loading = false,
  emptyMessage = 'No data available',
  hover = true,
}) => {
  return (
    <div className="w-full overflow-x-auto">
      <table className="w-full">
        {/* Header */}
        <thead className="border-b border-border">
          <tr>
            {columns.map((column) => (
              <th
                key={column.accessor}
                style={{ width: column.width }}
                className={`
                  px-4 py-3 text-small font-semibold text-text-muted uppercase tracking-wider
                  ${column.align === 'right' ? 'text-right' : column.align === 'center' ? 'text-center' : 'text-left'}
                `}
              >
                {column.header}
              </th>
            ))}
          </tr>
        </thead>
        
        {/* Body */}
        <tbody>
          {loading ? (
            <tr>
              <td colSpan={columns.length} className="px-4 py-12 text-center text-text-muted">
                <div className="flex items-center justify-center gap-3">
                  <div className="w-5 h-5 border-2 border-accent-primary border-t-transparent rounded-full animate-spin" />
                  <span>Loading data...</span>
                </div>
              </td>
            </tr>
          ) : data.length === 0 ? (
            <tr>
              <td colSpan={columns.length} className="px-4 py-12 text-center text-text-muted">
                {emptyMessage}
              </td>
            </tr>
          ) : (
            data.map((row, rowIndex) => (
              <tr
                key={rowIndex}
                className={`
                  border-b border-border-subtle
                  transition-colors duration-150
                  ${hover ? 'hover:bg-surface-hover' : ''}
                `}
              >
                {columns.map((column) => (
                  <td
                    key={column.accessor}
                    className={`
                      px-4 py-4 text-body text-text-secondary
                      ${column.align === 'right' ? 'text-right' : column.align === 'center' ? 'text-center' : 'text-left'}
                    `}
                  >
                    {column.render
                      ? column.render(row[column.accessor], row)
                      : row[column.accessor]}
                  </td>
                ))}
              </tr>
            ))
          )}
        </tbody>
      </table>
    </div>
  );
};
