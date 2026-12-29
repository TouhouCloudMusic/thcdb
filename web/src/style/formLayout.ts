import * as stylex from "@stylexjs/stylex"

import { px } from "./tokens.stylex"

export const formLayout = stylex.create({
	grid: {
		containerType: "inline-size",
		display: "grid",
		gridTemplateColumns: "repeat(5, minmax(0, 1fr))",
		alignItems: "start",
		alignContent: "start",
		columnGap: px[8],
		rowGap: px[32],
		padding: px[32],
	},
	conflicts: {
		display: "flex",
		flexDirection: "column",
		alignItems: "stretch",
	},
	fields: {
		display: { default: "flex", ":empty": "none" },
		flexDirection: "column",
		gap: px[32],
		minWidth: 0,
	},
	main: {
		gridColumn: {
			default: "1 / -1",
			"@container (min-width: 56rem)": "1 / span 2",
		},
	},
	side: {
		gridColumn: {
			default: "1 / -1",
			"@container (min-width: 56rem)": "3 / -1",
		},
	},
	wide: {
		gridColumn: {
			default: "1 / -1",
			"@container (min-width: 56rem)": "1 / span 3",
		},
	},
	full: { gridColumn: "1 / -1" },
})
