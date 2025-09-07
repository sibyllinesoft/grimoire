
import React, { useState, useEffect, useCallback, useMemo } from 'react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip } from 'recharts';
import { format, subDays } from 'date-fns';
import debounce from 'lodash.debounce';

interface MetricData {
  timestamp: string;
  value: number;
  category: string;
}

const Dashboard: React.FC = ({ apiEndpoint, refreshInterval = 30000 }) => {
  const [metrics, setMetrics] = useState<MetricData[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const debouncedFetchMetrics = useCallback(
    debounce(async () => {
      try {
        setLoading(true);
        setError(null);

        const response = await fetch(`${apiEndpoint}/metrics`, {
          headers: {
            'Authorization': `Bearer ${localStorage.getItem('authToken')}`,
            'Content-Type': 'application/json'
          }
        });

        if (!response.ok) {
          throw new Error(`HTTP error! status: ${response.status}`);
        }

        const data = await response.json();
        setMetrics(data.metrics || []);
      } catch (err) {
        console.error('Failed to fetch metrics:', err);
        setError(err instanceof Error ? err.message : 'Unknown error');
      } finally {
        setLoading(false);
      }
    }, 300),
    [apiEndpoint]
  );

  useEffect(() => {
    debouncedFetchMetrics();
    const interval = setInterval(debouncedFetchMetrics, refreshInterval);
    return () => clearInterval(interval);
  }, [debouncedFetchMetrics, refreshInterval]);

  if (loading && !metrics.length) {
    return <div className="loading">Loading dashboard...</div>;
  }

  if (error) {
    return <div className="error">Error: {error}</div>;
  }

  return (
    <div className="dashboard">
      <h1>Analytics Dashboard</h1>
      <LineChart width={800} height={400} data={metrics}>
        <CartesianGrid strokeDasharray="3 3" />
        <XAxis dataKey="timestamp" />
        <YAxis />
        <Tooltip />
        <Line type="monotone" dataKey="value" stroke="#8884d8" />
      </LineChart>
    </div>
  );
};

export default Dashboard;
