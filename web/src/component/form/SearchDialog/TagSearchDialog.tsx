import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { Tag } from "@thc/api"
import type { JSX } from "solid-js"

import { TAG_TYPE_LABELS } from "~/domain/tag/constants"
import { colors, lineHeights, fontSizes } from "~/style/tokens.stylex"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useTagSearch } from "./useTagSearch"

const styles = stylex.create({
	title: { fontSize: fontSizes.lg, lineHeight: lineHeights.lg },
	type: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
})

type TagSearchDialogProps = {
	onSelect: (tag: Tag) => void
	filter?: (tag: Tag) => boolean
	trigger: JSX.Element
}

export function TagSearchDialog(props: TagSearchDialogProps): JSX.Element {
	const { t } = useLingui()
	const { searchKeyword, onInput, items } = useTagSearch(() => props.filter)

	return (
		<EntitySearchDialog
			trigger={props.trigger}
			onSelect={props.onSelect}
			title={t`Search Tag`}
			value={searchKeyword()}
			onInput={onInput}
			items={items()}
			label={(tag) => (
				<>
					<span {...stylex.attrs(styles.title)}>{tag.name}</span>
					<span {...stylex.attrs(styles.type)}>
						{t(TAG_TYPE_LABELS[tag.type])}
					</span>
				</>
			)}
		/>
	)
}
