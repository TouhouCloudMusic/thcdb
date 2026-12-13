import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { ArrowDownIcon, ArrowUpIcon } from "@thc/icons/radix"

import { Button } from "~/component/atomic/button"
import { px } from "~/style/tokens.stylex"

const styles = stylex.create({
	actions: {
		display: "inline-flex",
		flexShrink: 0,
		gap: px[4],
	},
})

type Props = {
	index: number
	count: number
	onMove: (from: number, to: number) => void
}

export function ReorderButtons(props: Props) {
	const { t } = useLingui()
	return (
		<span {...stylex.attrs(styles.actions)}>
			<Button
				type="button"
				appearance="ghost"
				tone="gray"
				size="sm"
				aria-label={t`Move item up`}
				title={t`Move item up`}
				disabled={props.index === 0}
				onClick={() => props.onMove(props.index, props.index - 1)}
			>
				<Button.Icon>
					<ArrowUpIcon />
				</Button.Icon>
			</Button>
			<Button
				type="button"
				appearance="ghost"
				tone="gray"
				size="sm"
				aria-label={t`Move item down`}
				title={t`Move item down`}
				disabled={props.index === props.count - 1}
				onClick={() => props.onMove(props.index, props.index + 1)}
			>
				<Button.Icon>
					<ArrowDownIcon />
				</Button.Icon>
			</Button>
		</span>
	)
}
