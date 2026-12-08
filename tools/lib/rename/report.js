'use strict';
// Print a plan or a check as text or JSON. One job: output. No rule or file logic here.

const TOP = 12;

function topFolders(entries, pick) {
	const counts = {};
	for (const e of entries) {
		const parts = e.file.split('/');
		const key = parts[0] === 'addon' || parts[0] === 'rust' || parts[0] === 'tools' ? parts.slice(0, 2).join('/') : parts[0];
		counts[key] = (counts[key] || 0) + pick(e);
	}
	return Object.entries(counts).filter(([, n]) => n > 0).sort((a, b) => b[1] - a[1]);
}

function planSummary(plan, scopes) {
	const t = plan.totals;
	return {
		scopes: scopes && scopes.length ? scopes : 'all',
		filesListed: t.files,
		textFilesScanned: t.scanned,
		filesChanged: t.filesChanged,
		occurrencesChanged: t.occurrences,
		byKind: t.byKind,
		leftForOtherScopes: t.skippedByScope,
		pathsMoved: plan.pathMoves.length,
		protectedHits: t.protectedHits,
		protectedFiles: Object.fromEntries(Object.entries(plan.protectedFiles).map(([id, set]) => [id, set.size])),
		collisions: plan.collisions,
		binaryFilesWithName: plan.binaryHits,
		binaryByExtensionSkipped: plan.skippedBinaryExt.length,
		topFoldersByOccurrences: topFolders(plan.entries, (e) => (e.result ? e.result.changed : 0)).slice(0, TOP),
		topFoldersByMoves: topFolders(plan.pathMoves, () => 1).slice(0, TOP),
	};
}

function planText(summary) {
	const lines = [];
	lines.push(`rename plan, scopes: ${Array.isArray(summary.scopes) ? summary.scopes.join(', ') : summary.scopes}`);
	lines.push(`files listed ${summary.filesListed}, text files read ${summary.textFilesScanned}, files changed ${summary.filesChanged}`);
	lines.push(`occurrences changed ${summary.occurrencesChanged} (${Object.entries(summary.byKind).map(([k, n]) => `${k} ${n}`).join(', ') || 'none'})`);
	if (summary.leftForOtherScopes) lines.push(`occurrences left for other scopes ${summary.leftForOtherScopes}`);
	lines.push(`paths moved ${summary.pathsMoved}`);
	lines.push('');
	lines.push('protected names kept (hits, files):');
	const ids = Object.keys(summary.protectedHits).sort((a, b) => summary.protectedHits[b] - summary.protectedHits[a]);
	for (const id of ids) lines.push(`  ${id}: ${summary.protectedHits[id]} in ${summary.protectedFiles[id]} files`);
	if (!ids.length) lines.push('  none');
	lines.push('');
	lines.push('top folders by occurrences:');
	for (const [k, n] of summary.topFoldersByOccurrences) lines.push(`  ${String(n).padStart(6)}  ${k}`);
	lines.push('top folders by moves:');
	for (const [k, n] of summary.topFoldersByMoves) lines.push(`  ${String(n).padStart(6)}  ${k}`);
	lines.push('');
	lines.push(`path collisions: ${summary.collisions.length}`);
	for (const c of summary.collisions.slice(0, 20)) lines.push(`  ${c.path} from ${c.from.join(' and ')}`);
	lines.push(`binary files that hold the name (need a tool, not this script): ${summary.binaryFilesWithName.length}`);
	for (const f of summary.binaryFilesWithName.slice(0, 30)) lines.push(`  ${f}`);
	lines.push(`files skipped by extension: ${summary.binaryByExtensionSkipped}`);
	return lines.join('\n');
}

function checkText(check) {
	if (!check.files.length && !check.paths.length) return 'check: no unprotected old name left';
	const lines = [`check: ${check.files.length} files and ${check.paths.length} paths still hold the old name`];
	for (const f of check.files.slice(0, 40)) lines.push(`  ${f.file}:${f.first}  (${f.count})`);
	if (check.files.length > 40) lines.push(`  ... and ${check.files.length - 40} more files`);
	for (const p of check.paths.slice(0, 20)) lines.push(`  path ${p}`);
	return lines.join('\n');
}

module.exports = { planSummary, planText, checkText };
