import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import { PipLogPage } from './pages/PipLogPage';
import './index.css';

const isPipLog =
  typeof window !== 'undefined' &&
  new URLSearchParams(window.location.search).get('view') === 'pip-log';

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {isPipLog ? <PipLogPage /> : <App />}
  </React.StrictMode>
);
