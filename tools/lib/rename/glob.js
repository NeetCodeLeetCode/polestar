'use strict';
// A tiny glob matcher for repository paths (forward slashes): `**` crosses folders, `*` and `?` stay inside one.
// One job: turn glob lists into a test function, so no rename module hand-rolls its own path matching.

function globToRegExp(glob) {
	let out = '';
	for (let i = 0; i < glob.length; i++) {
		const c = glob[i];
		if (c === '*') {
			if (glob[i + 1] === '*') {
				i++;
				if (glob[i + 1] === '/') { i++; out += '(?:.*/)?'; } else out += '.*';
			} else out += '[^/]*';
		} else if (c === '?') out += '[^/]';
		else out += c.replace(/[.+^${}()|[\]\\]/g, '\\$&');
	}
	return new RegExp(`^${out}$`);
}

function matcher(globs) {
	const list = (globs || []).map(globToRegExp);
	return (p) => list.some((re) => re.test(p));
}

module.exports = { globToRegExp, matcher };
