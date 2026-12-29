import { Form, reset } from "@formisch/solid"
import type { FormProps, FormSchema } from "@formisch/solid"
import { createMemo, createSignal, splitProps } from "solid-js"

import { ReferenceContext } from "~/component/form/reference"
import type { CorrectionEditReferences } from "~/hey-api"

type Group = keyof CorrectionEditReferences
export type FormReferences = Partial<
	Record<Group, readonly ({ id: number | undefined } | undefined)[]>
>

function invalidIds(references?: CorrectionEditReferences) {
	const ids = new Set<string>()
	if (!references) return ids
	for (const [group, entries] of Object.entries(references)) {
		for (const entry of entries) {
			if (entry.kind === "Unresolved") ids.add(`${group}:${entry.id}`)
		}
	}
	return ids
}

export function createReferenceValidation(
	initial: CorrectionEditReferences | undefined,
	current: () => FormReferences,
) {
	const [invalid, setInvalid] = createSignal(invalidIds(initial))
	const reportInvalid = (references: CorrectionEditReferences) => {
		setInvalid((previous) => new Set([...previous, ...invalidIds(references)]))
	}
	const isInvalid = (group: string, id: number) =>
		invalid().has(`${group}:${id}`)
	const count = createMemo(() => {
		if (!invalid().size) return 0
		let total = 0
		for (const [group, entries] of Object.entries(current())) {
			for (const entry of entries) {
				if (entry?.id !== undefined && isInvalid(group, entry.id)) total += 1
			}
		}
		return total
	})

	function CorrectionForm<TSchema extends FormSchema>(
		props: Omit<FormProps<TSchema>, "onReset"> & {
			onReset: () => void
			resetForm?: () => void
		},
	) {
		const [local, formProps] = splitProps(props, ["onReset", "resetForm"])
		return (
			<ReferenceContext.Provider value={{ isInvalid, count }}>
				<Form
					{...formProps}
					onReset={(event) => {
						event.preventDefault()
						event.stopImmediatePropagation()
						if (local.resetForm) local.resetForm()
						else reset(props.of)
						local.onReset()
					}}
				/>
			</ReferenceContext.Provider>
		)
	}

	return { CorrectionForm, count, reportInvalid }
}
