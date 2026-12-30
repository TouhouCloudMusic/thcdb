import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { Cross1Icon, PlusIcon } from "@thc/icons/radix"
import { createMemo, createUniqueId, untrack } from "solid-js"

import { Button } from "~/component/atomic/button"
import { InputField } from "~/component/atomic/form/Input"
import { Intersperse } from "~/component/data/Intersperse"
import { formStyles, dividerStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { FieldArrayFallback } from "./FieldArrayFallback"
import { ReorderButtons } from "./ReorderButtons"
import type { ArrayField } from "./types"

const styles = stylex.create({
	root: {
		display: "flex",
		minHeight: px[128],
		minInlineSize: 0,
		borderWidth: 0,
		padding: 0,
		margin: 0,
		flexDirection: "column",
	},
	header: {
		marginBottom: px[16],
		display: "flex",
		placeContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	label: { margin: 0 },
	add: { height: "max-content", padding: px[8] },
	icon: { width: px[16], height: px[16] },
	list: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
		gap: px[8],
	},
})

const rowStyles = stylex.create({
	row: {
		display: "grid",
		gridTemplateColumns: "minmax(0,1fr) auto auto",
		columnGap: px[8],
	},
	error: { gridColumnStart: "1" },
	remove: { width: "fit-content" },
})

function TextListRow(props: {
	field: ArrayField<string>
	index: number
	inputLabel: string
	inputMode?: "text" | "url"
	removeLabel: string
}) {
	const index = createMemo(() => props.index)
	const field = untrack(() => props.field.fieldAt(index))

	const removeItem = () => props.field.remove(props.index)

	return (
		<InputField.Root
			as="li"
			styles={rowStyles.row}
		>
			<InputField.Input
				{...field.props}
				id={field.path.join(".")}
				inputMode={props.inputMode}
				aria-label={props.inputLabel}
				placeholder={props.inputLabel}
				value={field.input ?? ""}
			/>
			<ReorderButtons
				index={props.index}
				count={props.field.items.length}
				onMove={props.field.move}
			/>
			<Button
				type="button"
				aria-label={props.removeLabel}
				onClick={removeItem}
				appearance="ghost"
				tone="gray"
				size="sm"
				styles={rowStyles.remove}
			>
				<Button.Icon>
					<Cross1Icon />
				</Button.Icon>
			</Button>
			<InputField.Error styles={rowStyles.error}>
				{field.errors?.[0]}
			</InputField.Error>
		</InputField.Root>
	)
}

export function TextListField(props: {
	field: ArrayField<string>
	label: string
	inputLabel: string
	inputMode?: "text" | "url"
	addLabel: string
	removeLabel: string
	styles?: StyleXStyles
}) {
	const labelId = createUniqueId()

	return (
		<fieldset
			aria-labelledby={labelId}
			{...stylex.attrs(styles.root, props.styles)}
		>
			<div {...stylex.attrs(styles.header)}>
				<span
					id={labelId}
					{...stylex.attrs(formStyles.label, styles.label)}
				>
					{props.label}
				</span>
				<Button
					type="button"
					aria-label={props.addLabel}
					onClick={props.field.append}
					appearance="ghost"
					tone="gray"
					styles={styles.add}
				>
					<PlusIcon {...stylex.attrs(styles.icon)} />
				</Button>
			</div>

			<ul {...stylex.attrs(styles.list)}>
				<Intersperse
					of={props.field.items}
					with={
						<li
							aria-hidden="true"
							{...stylex.attrs(dividerStyles.horizontal)}
						></li>
					}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<TextListRow
							field={props.field}
							index={index()}
							inputLabel={props.inputLabel}
							inputMode={props.inputMode}
							removeLabel={props.removeLabel}
						/>
					)}
				</Intersperse>
			</ul>
		</fieldset>
	)
}
