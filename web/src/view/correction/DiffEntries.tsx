import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { For, Show } from "solid-js"

import type { CorrectionDiffEntry } from "~/hey-api"
import { palette } from "~/style/color/palette.stylex"
import {
	radius,
	colors,
	fonts,
	lineHeights,
	fontSizes,
	px,
} from "~/style/tokens.stylex"

const styles = stylex.create({
	fieldChild: {
		marginBlockEnd: { default: null, ":not(:last-child)": px[4] },
	},
	listChild: {
		borderBottomWidth: { default: null, ":not(:last-child)": "1px" },
		borderBottomStyle: { default: null, ":not(:last-child)": "solid" },
		borderColor: palette.slate[200],
	},
	before: {
		backgroundColor: palette.reimu[100],
		borderColor: palette.reimu[200],
	},
	after: {
		backgroundColor: palette.green[100],
		borderColor: palette.green[200],
	},
	mobileValueLabel: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		fontWeight: 500,
		letterSpacing: ".025em",
		color: colors.textTertiary,
		display: { default: null, "@media (min-width: 48rem)": "none" },
	},
	value: {
		marginTop: 0,
		marginRight: 0,
		marginBottom: 0,
		marginLeft: 0,
		maxHeight: px[256],
		overflow: "auto",
		borderRadius: radius.md,
		borderTopWidth: "1px",
		borderTopStyle: "solid",
		borderRightWidth: "1px",
		borderRightStyle: "solid",
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderLeftWidth: "1px",
		borderLeftStyle: "solid",
		paddingLeft: px[12],
		paddingRight: px[12],
		paddingTop: px[8],
		paddingBottom: px[8],
		fontFamily: fonts.mono,
		fontSize: fontSizes.xs,
		lineHeight: "1.25rem",
		whiteSpace: "pre-wrap",
		color: palette.slate[800],
	},
	diffColumns: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		display: { default: "none", "@media (min-width: 48rem)": "grid" },
		borderColor: palette.slate[200],
		gridTemplateColumns: {
			default: null,
			"@media (min-width: 48rem)": "12rem 1fr 1fr",
		},
		gap: { default: null, "@media (min-width: 48rem)": px[12] },
		paddingLeft: { default: null, "@media (min-width: 48rem)": px[16] },
		paddingRight: { default: null, "@media (min-width: 48rem)": px[16] },
		paddingTop: { default: null, "@media (min-width: 48rem)": px[8] },
		paddingBottom: { default: null, "@media (min-width: 48rem)": px[8] },
	},
	columnLabel: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		fontWeight: 500,
		letterSpacing: ".025em",
		color: colors.textTertiary,
	},
	item: {
		display: "grid",
		gap: px[12],
		paddingLeft: px[16],
		paddingRight: px[16],
		paddingTop: px[12],
		paddingBottom: px[12],
		gridTemplateColumns: {
			default: null,
			"@media (min-width: 48rem)": "12rem 1fr 1fr",
		},
		alignItems: { default: null, "@media (min-width: 48rem)": "flex-start" },
	},
	fieldNameCell: { minWidth: 0 },
	fieldName: {
		overflow: "hidden",
		textOverflow: "ellipsis",
		whiteSpace: "nowrap",
		fontFamily: fonts.mono,
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		color: colors.textSecondary,
	},
	diffStatus: {
		paddingLeft: px[16],
		paddingRight: px[16],
		paddingTop: px[12],
		paddingBottom: px[12],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
})

const DIFF_TONE = {
	before: styles.before,
	after: styles.after,
}

type DiffValueProps = {
	label: string
	value: CorrectionDiffEntry["before" | "after"]
	variant: "before" | "after"
}

function DiffValue(props: DiffValueProps) {
	const { t } = useLingui()

	return (
		<div>
			<div {...stylex.attrs(styles.fieldChild, styles.mobileValueLabel)}>
				{props.label}
			</div>
			<pre
				{...stylex.attrs(
					styles.value,
					DIFF_TONE[props.variant],
					styles.fieldChild,
				)}
			>
				{props.value === undefined
					? t`None`
					: JSON.stringify(props.value, null, 2)}
			</pre>
		</div>
	)
}

type DiffEntriesProps = {
	changes: CorrectionDiffEntry[]
}

export function DiffEntries(props: DiffEntriesProps) {
	const { t } = useLingui()

	return (
		<Show
			when={props.changes.length > 0}
			fallback={
				<div
					{...stylex.attrs(styles.listChild, styles.diffStatus)}
				>{t`No changes detected.`}</div>
			}
		>
			<div>
				<div {...stylex.attrs(styles.diffColumns)}>
					<div {...stylex.attrs(styles.columnLabel)}>{t`Field`}</div>
					<div {...stylex.attrs(styles.columnLabel)}>{t`Before`}</div>
					<div {...stylex.attrs(styles.columnLabel)}>{t`After`}</div>
				</div>
				<ul>
					<For each={props.changes}>
						{(entry) => (
							<li {...stylex.attrs(styles.listChild, styles.item)}>
								<div {...stylex.attrs(styles.fieldNameCell)}>
									<div
										{...stylex.attrs(styles.fieldName)}
										title={entry.path}
									>
										{entry.path}
									</div>
								</div>
								<DiffValue
									label={t`Before`}
									value={entry.before}
									variant="before"
								/>
								<DiffValue
									label={t`After`}
									value={entry.after}
									variant="after"
								/>
							</li>
						)}
					</For>
				</ul>
			</div>
		</Show>
	)
}
