import * as stylex from "@stylexjs/stylex"
import type { ParentProps } from "solid-js"

import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"

import { PageLayout } from "./PageLayout"

const styles = stylex.create({
	page: {
		display: "grid",
		gridTemplateRows: "auto 1fr",
	},
	title: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderColor: palette.slate[300],
		padding: px[32],
	},
})

export function FormPageLayout(props: ParentProps<{ title: string }>) {
	return (
		<PageLayout styles={styles.page}>
			<h1 {...stylex.attrs(typography.heading.md, styles.title)}>
				{props.title}
			</h1>
			{props.children}
		</PageLayout>
	)
}
