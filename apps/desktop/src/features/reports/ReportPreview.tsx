import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

/**
 * Render the local Markdown report with a safe renderer. Raw HTML is not
 * enabled, so report content cannot inject markup into the WebView.
 */
export function ReportPreview({ content }: { content: string }) {
  return (
    <div className="report-markdown max-h-[65vh] overflow-auto rounded-xl border border-line bg-canvas px-4 py-3">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          a: ({ href, children }) => (
            <a href={href} target="_blank" rel="noreferrer noopener">
              {children}
            </a>
          ),
          table: ({ children }) => (
            <div className="my-3 overflow-x-auto">
              <table>{children}</table>
            </div>
          ),
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}
