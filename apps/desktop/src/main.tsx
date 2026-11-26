import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { BootstrapProvider } from "./components/Bootstrap";
import { ToastProvider } from "./components/Toast";
import { I18nProvider } from "./i18n";
import { ThemeProvider } from "./lib/theme";
import "./styles.css";

const root = document.getElementById("root");
if (!root) {
  throw new Error("Root element is missing");
}

createRoot(root).render(
  <StrictMode>
    <I18nProvider>
      <ThemeProvider>
        <ToastProvider>
          <BootstrapProvider>
            <App />
          </BootstrapProvider>
        </ToastProvider>
      </ThemeProvider>
    </I18nProvider>
  </StrictMode>,
);
