import * as stylex from "@stylexjs/stylex"
import type { ParentProps } from "solid-js"
import { Show } from "solid-js"

import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"

const styles = stylex.create({
	page: { display: "flex", flexDirection: "column", gap: "1lh" },
	header: { display: "flex", flexDirection: "column", gap: px[16] },
	description: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
	},
})

export function AuthPage(
	props: ParentProps<{ title: string; description?: string }>,
) {
	return (
		<div {...stylex.attrs(styles.page)}>
			<header {...stylex.attrs(styles.header)}>
				<h1 {...stylex.attrs(typography.heading.md)}>{props.title}</h1>
				<Show when={props.description}>
					<p {...stylex.attrs(styles.description)}>{props.description}</p>
				</Show>
			</header>
			<div>{props.children}</div>
		</div>
	)
}
