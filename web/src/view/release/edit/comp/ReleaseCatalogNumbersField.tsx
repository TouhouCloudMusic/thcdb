import { useField, useFieldArray, insert, move, remove } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { Cross1Icon, Pencil1Icon, PlusIcon } from "@thc/icons/radix"
import { For } from "solid-js"

import { Button } from "~/component/atomic/button"
import { InputField } from "~/component/atomic/form/Input"
import { FieldArrayFallback } from "~/component/form"
import { ReferenceValue } from "~/component/form/ReferenceValue"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { LabelSearchDialog } from "~/component/form/SearchDialog"
import { formStyles } from "~/style/primitives"
import { colors, px } from "~/style/tokens.stylex"

import { entityInfoStyles } from "./entityInfo.stylex"
import type { ReleaseFormStore } from "./types"

const styles = stylex.create({
	field: {
		containerType: "inline-size",
		display: "flex",
		minHeight: px[128],
		flexDirection: "column",
	},
	header: {
		marginBottom: px[16],
		display: "flex",
		placeContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	label: { margin: "0rem" },
	addButton: { height: "max-content", padding: px[8] },
	icon: { width: px[16], height: px[16] },
	list: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
		gap: px[8],
	},
})

const rowStyles = stylex.create({
	item: {
		display: "grid",
		gridTemplateColumns: {
			default: "minmax(0,1fr) auto",
			"@container (min-width: 28rem)": "repeat(2,minmax(0,1fr)) auto auto auto",
		},
		overflowWrap: "anywhere",
		alignItems: "center",
		gap: px[8],
	},
	catalog: {
		gridColumn: { default: "1 / -1", "@container (min-width: 28rem)": "auto" },
	},
	placeholder: { color: colors.textTertiary },
	removeButton: { justifySelf: "end", padding: px[8] },
})

function CatalogNumberRow(props: {
	of: ReleaseFormStore
	index: number
	count: number
}) {
	const { t } = useLingui()

	const catalogNumber = useField(
		() => props.of,
		() => ({
			path: ["data", "catalog_numbers", props.index, "catalog_number"],
		}),
	)

	const label = useField(
		() => props.of,
		() => ({
			path: ["data", "catalog_numbers", props.index, "label"],
		}),
	)
	const removeCatalogNumber = () =>
		remove(props.of, {
			path: ["data", "catalog_numbers"],
			at: props.index,
		})

	return (
		<li {...stylex.attrs(rowStyles.item)}>
			<InputField.Root styles={rowStyles.catalog}>
				<InputField.Input
					{...catalogNumber.props}
					placeholder={t`Catalog No.`}
					value={catalogNumber.input}
				/>
				<InputField.Error>{catalogNumber.errors?.[0]}</InputField.Error>
			</InputField.Root>
			<ReferenceValue
				group="labels"
				value={label.input}
				empty={
					<span
						{...stylex.attrs(rowStyles.placeholder)}
					>{t`No label selected`}</span>
				}
				invalidAction={
					<Button
						appearance="ghost"
						tone="gray"
						size="sm"
						onClick={() => label.onInput(undefined)}
					>
						{t`Clear label`}
					</Button>
				}
			>
				{(value) => (
					<span {...stylex.attrs(entityInfoStyles.name)}>{value().name}</span>
				)}
			</ReferenceValue>
			<LabelSearchDialog
				onSelect={label.onInput}
				icon={<Pencil1Icon />}
			/>
			<Button
				aria-label={t`Remove catalog number`}
				onClick={removeCatalogNumber}
				appearance="ghost"
				tone="gray"
				size="sm"
				styles={rowStyles.removeButton}
			>
				<Button.Icon>
					<Cross1Icon />
				</Button.Icon>
			</Button>
			<ReorderButtons
				index={props.index}
				count={props.count}
				onMove={(from, to) =>
					move(props.of, { path: ["data", "catalog_numbers"], from, to })
				}
			/>
		</li>
	)
}

export function ReleaseCatalogNumbersField(props: {
	of: ReleaseFormStore
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	const catalogNumbers = useFieldArray(() => props.of, {
		path: ["data", "catalog_numbers"],
	})

	const addCatalogNumber = () => {
		insert(props.of, {
			path: catalogNumbers.path,
		})
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.header)}>
				<label
					{...stylex.attrs(formStyles.label, styles.label)}
				>{t`Catalog Numbers`}</label>
				<Button
					onClick={addCatalogNumber}
					appearance="ghost"
					tone="gray"
					styles={styles.addButton}
				>
					<PlusIcon {...stylex.attrs(styles.icon)} />
				</Button>
			</div>
			<ul {...stylex.attrs(styles.list)}>
				<For
					each={catalogNumbers.items}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<CatalogNumberRow
							of={props.of}
							index={index()}
							count={catalogNumbers.items.length}
						/>
					)}
				</For>
			</ul>
		</div>
	)
}
