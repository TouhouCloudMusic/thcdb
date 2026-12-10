import * as stylex from "@stylexjs/stylex"

import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"

export const authStyles = stylex.create({
	form: { display: "flex", flexDirection: "column" },
	formContent: { display: "flex", flexDirection: "column", gap: px[8] },
	fields: { display: "flex", flexDirection: "column", gap: px[16] },
	formError: { marginTop: 0 },
	actions: {
		display: "flex",
		gap: px[8],
		marginBlockStart: px[20],
		marginBlockEnd: px[16],
	},
	submitButton: { width: "100%" },
	fieldLabel: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
	input: { height: px[32], width: "100%" },
})
