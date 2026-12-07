import { describe, expect, it } from 'vitest';
import { renderMarkdown } from '../../src/lib/utils/markdown';

describe('renderMarkdown', () => {
	it('renders headings, bold, italic, code and lists', () => {
		const html = renderMarkdown('# Título\n\n**forte** e *ênfase* e `código`\n\n- um\n- dois');
		expect(html).toContain('<h1>Título</h1>');
		expect(html).toContain('<strong>forte</strong>');
		expect(html).toContain('<em>ênfase</em>');
		expect(html).toContain('<code>código</code>');
		expect(html).toContain('<ul><li>um</li><li>dois</li></ul>');
	});

	it('escapes HTML before applying markdown', () => {
		const html = renderMarkdown('<script>alert("x")</script>');
		expect(html).not.toContain('<script>');
		expect(html).toContain('&lt;script&gt;');
		expect(html).toContain('&quot;x&quot;');
	});
});
