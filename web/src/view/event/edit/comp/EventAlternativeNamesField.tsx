import { insert, move, remove, useField, useFieldArray } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import { Cross1Icon, PlusIcon } from "@thc/icons/radix"
import { For } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { FieldArrayFallback } from "~/component/form"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { useEventForm } from "../context"

const styles = stylex.create({
	field: { display: "flex", minHeight: px[128], flexDirection: "column" },
	fieldHeader: {
		marginBottom: px[16],
		display: "flex",
		alignContent: "space-between",
		justifyContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	fieldLabel: { margin: 0 },
	editButton: { height: "max-content", padding: px[8] },
	editIcon: { width: px[16], height: px[16] },
	names: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
		gap: px[8],
	},
})

const rowStyles = stylex.create({
	nameRow: { display: "flex", gap: px[8] },
	nameInput: { flexGrow: 1, minWidth: 0 },
})

type Props = {
	styles?: StyleXStyles
}

function AlternativeNameRow(props: { index: number; count: number }) {
	const { t } = useLingui()
	const { formStore } = useEventForm()

	const name = useField(formStore, () => ({
		path: ["data", "alternative_names", props.index],
	}))
	const removeAltName = () =>
		remove(formStore, {
			path: ["data", "alternative_names"],
			at: props.index,
		})

	return (
		<li {...stylex.attrs(rowStyles.nameRow)}>
			<InputField.Root styles={rowStyles.nameInput}>
				<InputField.Input
					{...name.props}
					value={name.input ?? ""}
					placeholder={t`Name`}
				/>
				<InputField.Error>{name.errors?.[0]}</InputField.Error>
			</InputField.Root>
			<ReorderButtons
				index={props.index}
				count={props.count}
				onMove={(from, to) =>
					move(formStore, { path: ["data", "alternative_names"], from, to })
				}
			/>
			<Button
				onClick={removeAltName}
				appearance="ghost"
				tone="gray"
				size="sm"
			>
				<Button.Icon>
					<Cross1Icon />
				</Button.Icon>
			</Button>
		</li>
	)
}

export function EventAlternativeNamesField(props: Props) {
	const { t } = useLingui()
	const { formStore } = useEventForm()

	const alternativeNames = useFieldArray(formStore, {
		path: ["data", "alternative_names"],
	})

	const addAltName = () => insert(formStore, { path: alternativeNames.path })

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.fieldHeader)}>
				<label
					{...stylex.attrs(formStyles.label, styles.fieldLabel)}
				>{t`Alternative Names`}</label>
				<Button
					onClick={addAltName}
					appearance="ghost"
					tone="gray"
					styles={styles.editButton}
				>
					<PlusIcon {...stylex.attrs(styles.editIcon)} />
				</Button>
			</div>
			<FormComp.ErrorList errors={alternativeNames.errors} />
			<ul {...stylex.attrs(styles.names)}>
				<For
					each={alternativeNames.items}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<AlternativeNameRow
							index={index()}
							count={alternativeNames.items.length}
						/>
					)}
				</For>
			</ul>
		</div>
	)
}
