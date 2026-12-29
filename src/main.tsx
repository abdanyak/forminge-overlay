import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import { PipLogPage } from './pages/PipLogPage';
import './index.css';

const injectedView =
  typeof window !== 'undefined'
    ? (window as unknown as { __FORMINGE_VIEW__?: string }).__FORMINGE_VIEW__
    : undefined;
const isPipLog =
  injectedView === 'pip-log' ||
  (typeof window !== 'undefined' &&
    new URLSearchParams(window.location.search).get('view') === 'pip-log');

if (isPipLog && typeof document !== 'undefined') {
  document.documentElement.classList.add('pip-log-view');
  document.documentElement.style.background = 'transparent';
  document.body.style.background = 'transparent';
  const rootEl = document.getElementById('root');
  if (rootEl) rootEl.style.background = 'transparent';
}

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {isPipLog ? <PipLogPage /> : <App />}
  </React.StrictMode>
);
