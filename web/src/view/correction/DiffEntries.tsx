import { msg } from "@lingui/core/macro"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { For, Show } from "solid-js"
import * as v from "valibot"

import { DateWithPrecision } from "~/domain/shared"
import type { CorrectionDiffEntry, EntityType } from "~/hey-api"
import { vDateRange } from "~/hey-api/valibot.gen"
import { palette } from "~/style/color/palette.stylex"
import {
	radius,
	colors,
	fonts,
	lineHeights,
	fontSizes,
	px,
} from "~/style/tokens.stylex"

import { datesLabel, RECORDING_PERIOD } from "./dateLabels"

const styles = stylex.create({
	container: { containerType: "inline-size" },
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
		display: { default: null, "@container (min-width: 48rem)": "none" },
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
		overflowWrap: "anywhere",
		color: palette.slate[800],
	},
	diffColumns: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		display: { default: "none", "@container (min-width: 48rem)": "grid" },
		borderColor: palette.slate[200],
		gridTemplateColumns: {
			default: null,
			"@container (min-width: 48rem)": "12rem 1fr 1fr",
		},
		gap: { default: null, "@container (min-width: 48rem)": px[12] },
		paddingLeft: { default: null, "@container (min-width: 48rem)": px[16] },
		paddingRight: { default: null, "@container (min-width: 48rem)": px[16] },
		paddingTop: { default: null, "@container (min-width: 48rem)": px[8] },
		paddingBottom: { default: null, "@container (min-width: 48rem)": px[8] },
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
			"@container (min-width: 48rem)": "12rem 1fr 1fr",
		},
		alignItems: {
			default: null,
			"@container (min-width: 48rem)": "flex-start",
		},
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
	dateFieldName: { whiteSpace: "normal" },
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
	dateRange: boolean
	label: string
	value: CorrectionDiffEntry["before" | "after"]
	variant: "before" | "after"
}

function DiffValue(props: DiffValueProps) {
	const { t } = useLingui()
	const text = () => {
		if (props.value === undefined) return t`None`
		if (!props.dateRange) return JSON.stringify(props.value, null, 2)
		if (props.value === null) return t`None`
		const { start, end } = v.parse(vDateRange, props.value)
		const from = DateWithPrecision.display(start) ?? t`None`
		const to = DateWithPrecision.display(end) ?? t`None`
		return `${from} – ${to}`
	}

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
				{text()}
			</pre>
		</div>
	)
}

function diffField(path: string, entityType: EntityType) {
	if (path === "dates") {
		return { label: datesLabel(entityType), dateRange: true }
	}
	if (path === "recording_period") {
		return { label: RECORDING_PERIOD, dateRange: true }
	}
	if (path === "search_terms") {
		return { label: msg`Search terms`, dateRange: false }
	}
	return { label: undefined, dateRange: false }
}

type DiffEntriesProps = {
	entityType: EntityType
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
			<div {...stylex.attrs(styles.container)}>
				<div {...stylex.attrs(styles.diffColumns)}>
					<div {...stylex.attrs(styles.columnLabel)}>{t`Field`}</div>
					<div {...stylex.attrs(styles.columnLabel)}>{t`Before`}</div>
					<div {...stylex.attrs(styles.columnLabel)}>{t`After`}</div>
				</div>
				<ul>
					<For each={props.changes}>
						{(entry) => {
							const { label, dateRange } = diffField(
								entry.path,
								props.entityType,
							)
							return (
								<li {...stylex.attrs(styles.listChild, styles.item)}>
									<div {...stylex.attrs(styles.fieldNameCell)}>
										<div
											{...stylex.attrs(
												styles.fieldName,
												dateRange && styles.dateFieldName,
											)}
											title={entry.path}
										>
											{label ? t(label) : entry.path}
										</div>
									</div>
									<DiffValue
										dateRange={dateRange}
										label={t`Before`}
										value={entry.before}
										variant="before"
									/>
									<DiffValue
										dateRange={dateRange}
										label={t`After`}
										value={entry.after}
										variant="after"
									/>
								</li>
							)
						}}
					</For>
				</ul>
			</div>
		</Show>
	)
}
