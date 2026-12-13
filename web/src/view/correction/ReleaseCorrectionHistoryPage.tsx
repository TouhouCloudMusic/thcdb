import { Trans, useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import type { Release } from "@thc/api"
import { createMemo, For, Show } from "solid-js"

import type { CorrectionHistoryItem } from "~/hey-api"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { link } from "~/style/link"
import { colors, fontSizes, lineHeights, px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import { formatTimestamp } from "~/utils/dateTime"

const styles = stylex.create({
	page: {
		padding: "clamp(1rem, 4vw, 2rem)",
	},
	main: {
		containerType: "inline-size",
		overflowWrap: "anywhere",
	},
	entries: {
		display: "grid",
		gridTemplateColumns: {
			default: "minmax(0, 1fr)",
			"@container (min-width: 40rem)": "minmax(14rem, 1fr) minmax(0, 2fr)",
		},
		columnGap: px[24],
		listStyleType: "none",
		paddingInlineStart: 0,
		marginBlockStart: px[32],
		marginBlockEnd: 0,
	},
	entry: {
		position: "relative",
		display: "grid",
		gridColumn: "1 / -1",
		gridTemplateColumns: "subgrid",
		alignItems: "baseline",
		rowGap: px[4],
		minInlineSize: 0,
		paddingBlockStart: { default: 0, ":not(:first-child)": px[8] },
		paddingBlockEnd: px[8],
		borderBlockEndWidth: { default: 0, ":not(:last-child)": "1px" },
		borderBlockEndStyle: "solid",
		borderBlockEndColor: palette.slate[200],
	},
	note: {
		margin: 0,
		minInlineSize: 0,
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
		whiteSpace: "pre-wrap",
	},
	meta: {
		display: "grid",
		justifyItems: "start",
		gap: px[2],
		minInlineSize: 0,
	},
	aboveRowLink: {
		position: "relative",
		zIndex: 1,
	},
	author: {
		fontSize: fontSizes.base,
		lineHeight: lineHeights.base,
	},
	date: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
		fontVariantNumeric: "tabular-nums",
	},
	rowLink: {
		position: "absolute",
		inset: 0,
		outline: { default: null, ":focus-visible": "2px solid currentColor" },
		outlineOffset: { default: null, ":focus-visible": "2px" },
	},
	empty: {
		paddingBlock: px[24],
		color: colors.textTertiary,
	},
})

function Revision(props: { item: CorrectionHistoryItem; previousId?: number }) {
	const { t } = useLingui()
	const timestamp = () => props.item.handled_at ?? props.item.created_at
	const dateText = createMemo(() => formatTimestamp(timestamp()))
	const dateLabel = () => {
		const text = dateText()
		if (!text) return
		return props.item.handled_at ? t`Approved: ${text}` : t`Created: ${text}`
	}
	return (
		<li {...stylex.attrs(styles.entry)}>
			<div {...stylex.attrs(styles.meta)}>
				<Link
					to="/profile/$username"
					params={{ username: props.item.author.name }}
					{...stylex.attrs(
						link.base,
						link.withUnderline,
						styles.author,
						styles.aboveRowLink,
					)}
				>
					{props.item.author.name}
				</Link>
				<Show when={dateText()}>
					<time
						dateTime={timestamp()}
						title={dateLabel()}
						{...stylex.attrs(styles.date, styles.aboveRowLink)}
					>
						{dateText()}
					</time>
				</Show>
			</div>
			<Link
				to="/correction/$id"
				params={{ id: props.item.id.toString() }}
				search={{ compare: props.previousId }}
				aria-label={[t`View changes by ${props.item.author.name}`, dateLabel()]
					.filter(Boolean)
					.join(", ")}
				{...stylex.attrs(link.base, styles.rowLink)}
			/>
			<Show when={props.item.description.trim()}>
				<p {...stylex.attrs(styles.note)}>{props.item.description}</p>
			</Show>
		</li>
	)
}

type ReleaseCorrectionHistoryPageProps = {
	release: Pick<Release, "id" | "title">
	items: CorrectionHistoryItem[]
	styles?: StyleXStyles
}

export function ReleaseCorrectionHistoryPage(
	props: ReleaseCorrectionHistoryPageProps,
) {
	return (
		<PageLayout styles={[styles.page, props.styles]}>
			<div {...stylex.attrs(styles.main)}>
				<header>
					<h1 {...stylex.attrs(typography.heading.md)}>
						<Trans>
							Correction history of{" "}
							<Link
								to="/release/$id"
								params={{ id: props.release.id.toString() }}
								{...stylex.attrs(link.base, link.withUnderline)}
							>
								{props.release.title}
							</Link>
						</Trans>
					</h1>
				</header>
				<Show
					when={props.items.length > 0}
					fallback={
						<p {...stylex.attrs(styles.empty)}>
							<Trans>No corrections yet.</Trans>
						</p>
					}
				>
					<ol {...stylex.attrs(styles.entries)}>
						<For each={props.items}>
							{(item, index) => (
								<Revision
									item={item}
									previousId={props.items[index() + 1]?.id}
								/>
							)}
						</For>
					</ol>
				</Show>
			</div>
		</PageLayout>
	)
}
