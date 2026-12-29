import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { PlusIcon } from "@thc/icons/radix"
import type { JSX } from "solid-js"
import { For, Suspense } from "solid-js"

import { Button } from "~/component/atomic/button"
import { Dialog } from "~/component/dialog"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"

import * as SearchDialog from "./__internal"
import { filterSearchItems } from "./useSearchTerm"

const styles = stylex.create({
	trigger: { height: "max-content", padding: px[8] },
	row: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
	},
	name: {
		textAlign: "left",
		fontSize: fontSizes.lg,
		lineHeight: lineHeights.lg,
		fontWeight: 300,
		color: colors.textPrimary,
	},
	add: {
		opacity: {
			default: 0,
			"@media (hover: hover)": { [stylex.when.ancestor(":hover")]: 1 },
		},
		transitionProperty: "opacity",
		transitionDuration: "150ms",
		transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
	},
	icon: { width: px[16], height: px[16], color: colors.textTertiary },
	title: { marginBlockStart: 0, marginBlockEnd: px[16] },
	header: { marginBottom: px[24] },
	input: { height: px[36], width: "100%" },
	select: { width: "100%" },
})

type EntitySearchDialogProps<T> = {
	title: JSX.Element
	filter?: (item: T) => boolean
	value: string
	onInput: (value: string) => void
	onSelect: (item: T) => void
	items?: T[] | undefined
	label: (item: T) => JSX.Element
} & (
	| { trigger: JSX.Element }
	| { icon: JSX.Element; disabled?: boolean | undefined }
)

export function EntitySearchDialog<T>(
	props: EntitySearchDialogProps<T>,
): JSX.Element {
	const { t } = useLingui()
	return (
		<SearchDialog.Root>
			{"trigger" in props ? (
				props.trigger
			) : (
				<Dialog.Trigger
					as={Button}
					disabled={props.disabled}
					appearance="ghost"
					tone="gray"
					styles={styles.trigger}
				>
					{props.icon}
				</Dialog.Trigger>
			)}
			<SearchDialog.Content>
				<div {...stylex.attrs(styles.header)}>
					<SearchDialog.Label styles={styles.title}>
						{props.title}
					</SearchDialog.Label>
					<SearchDialog.Input
						placeholder={t`Search...`}
						value={props.value}
						onInput={(event) => props.onInput(event.currentTarget.value)}
						styles={styles.input}
					/>
				</div>

				<ul {...stylex.attrs(SearchDialog.searchDialogStyles.list)}>
					<Suspense>
						<For each={filterSearchItems(props.items, props.filter)}>
							{(item) => (
								<li
									{...stylex.attrs(
										stylex.defaultMarker(),
										SearchDialog.searchDialogStyles.item,
									)}
								>
									<div
										{...stylex.attrs(SearchDialog.searchDialogStyles.indicator)}
									></div>
									<button
										type="button"
										{...stylex.attrs(styles.select)}
										onClick={() => props.onSelect(item)}
									>
										<div {...stylex.attrs(styles.row)}>
											<div {...stylex.attrs(styles.name)}>
												{props.label(item)}
											</div>
											<div {...stylex.attrs(styles.add)}>
												<PlusIcon {...stylex.attrs(styles.icon)} />
											</div>
										</div>
									</button>
								</li>
							)}
						</For>
					</Suspense>
				</ul>
			</SearchDialog.Content>
		</SearchDialog.Root>
	)
}
