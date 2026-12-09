import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { DotsHorizontalIcon } from "@thc/icons/radix"
import type { JSX } from "solid-js"

import { DropdownMenu } from "~/component/atomic"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"

const styles = stylex.create({
	heading: {
		display: "grid",
		gridTemplateColumns: "minmax(0, 1fr) auto",
		alignItems: "start",
		columnGap: px[8],
	},
	title: { overflowWrap: "anywhere" },
	actionIcon: { width: px[16], height: px[16] },
})

type EntityDetailHeadingProps = {
	title: string
	menuItems: JSX.Element
	styles?: StyleXStyles
}

export function EntityDetailHeading(props: EntityDetailHeadingProps) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.heading, props.styles)}>
			<h1 {...stylex.attrs(typography.heading.md, styles.title)}>
				{props.title}
			</h1>
			<DropdownMenu.Root
				placement="bottom-end"
				gutter={6}
			>
				<DropdownMenu.Trigger aria-label={t`Edit actions`}>
					<DropdownMenu.Icon>
						<DotsHorizontalIcon {...stylex.attrs(styles.actionIcon)} />
					</DropdownMenu.Icon>
				</DropdownMenu.Trigger>
				<DropdownMenu.Portal>
					<DropdownMenu.Content>{props.menuItems}</DropdownMenu.Content>
				</DropdownMenu.Portal>
			</DropdownMenu.Root>
		</div>
	)
}
