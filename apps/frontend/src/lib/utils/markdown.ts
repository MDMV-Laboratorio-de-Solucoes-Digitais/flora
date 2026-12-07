/**
 * Minimal markdown renderer for note previews.
 *
 * The source is HTML-escaped **before** any markup is applied, and the
 * supported subset (headings, bold, italic, inline code, unordered lists)
 * never emits raw HTML or links. That keeps `{@html}` safe: an injected
 * `<script>` can only appear as text.
 */

function escapeHtml(value: string): string {
	return value
		.replaceAll('&', '&amp;')
		.replaceAll('<', '&lt;')
		.replaceAll('>', '&gt;')
		.replaceAll('"', '&quot;');
}

function inline(text: string): string {
	return text
		.replaceAll(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
		.replaceAll(/\*(.+?)\*/g, '<em>$1</em>')
		.replaceAll(/`([^`]+)`/g, '<code>$1</code>');
}

export function renderMarkdown(source: string): string {
	const lines = escapeHtml(source).split(/\r?\n/);
	const html: string[] = [];
	let isInList = false;
	const closeList = () => {
		if (!isInList) return;
		html.push('</ul>');
		isInList = false;
	};
	for (const line of lines) {
		const heading = /^(#{1,3}) (.*)$/.exec(line);
		if (heading) {
			closeList();
			const level = heading[1].length;
			html.push(`<h${level}>${inline(heading[2])}</h${level}>`);
			continue;
		}
		const item = /^- (.*)$/.exec(line);
		if (item) {
			if (!isInList) {
				html.push('<ul>');
				isInList = true;
			}
			html.push(`<li>${inline(item[1])}</li>`);
			continue;
		}
		closeList();
		if (line.trim() === '') {
			html.push('<br>');
		} else {
			html.push(`<p>${inline(line)}</p>`);
		}
	}
	closeList();
	return html.join('');
}
