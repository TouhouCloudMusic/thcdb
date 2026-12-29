import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import { Cross1Icon, PlusIcon } from "@thc/icons/radix"
import type { Accessor } from "solid-js"
import { For, untrack } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { FieldArrayFallback } from "~/component/form"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import type { ArrayField } from "./types"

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

function AlternativeNameRow(props: {
	field: ArrayField<string>
	index: Accessor<number>
}) {
	const { t } = useLingui()
	const name = untrack(() => props.field.fieldAt(props.index))
	const removeAltName = () => props.field.remove(props.index())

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
				index={props.index()}
				count={props.field.items.length}
				onMove={props.field.move}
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

export function AlternativeNamesField(props: {
	field: ArrayField<string>
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.fieldHeader)}>
				<label
					{...stylex.attrs(formStyles.label, styles.fieldLabel)}
				>{t`Alternative Names`}</label>
				<Button
					onClick={props.field.append}
					appearance="ghost"
					tone="gray"
					styles={styles.editButton}
				>
					<PlusIcon {...stylex.attrs(styles.editIcon)} />
				</Button>
			</div>
			<FormComp.ErrorList errors={props.field.errors} />
			<ul {...stylex.attrs(styles.names)}>
				<For
					each={props.field.items}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<AlternativeNameRow
							field={props.field}
							index={index}
						/>
					)}
				</For>
			</ul>
		</div>
	)
}
