import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { createMemo, createResource, onCleanup, Show } from "solid-js"
import type { JSX } from "solid-js"

import { SessionGuard, AuthRequired } from "~/component/route"
import { px } from "~/style/tokens.stylex"
import { NotFound } from "~/view/NotFound"

import { MergedEditor } from "./CorrectionMerge"
import type { CorrectionEditor } from "./editor"
import { createEntityEdit } from "./model"
import type { EntityEdit, OutdatedEdit } from "./model"

const styles = stylex.create({
	container: {
		display: "flex",
		minHeight: px[384],
		alignItems: "center",
		justifyContent: "center",
		paddingTop: px[32],
		paddingRight: px[32],
		paddingBottom: px[32],
		paddingLeft: px[32],
	},
})

type CorrectionEditBoundaryProps<Data> = {
	editor: CorrectionEditor<Data>
	children: (form: EntityEdit<Data>) => JSX.Element
}

function CorrectionEditContent<Data>(props: CorrectionEditBoundaryProps<Data>) {
	const { t } = useLingui()
	const controller = new AbortController()
	onCleanup(() => controller.abort())

	const [result, { mutate }] = createResource(() =>
		props.editor.load(controller.signal),
	)
	const onPublishedChanged = (edit: OutdatedEdit) => {
		mutate({ kind: "Ready", edit, hasLocalChanges: true })
	}

	return (
		<Show
			when={result()}
			keyed
			fallback={<div {...stylex.attrs(styles.container)}>{t`Loading...`}</div>}
		>
			{(state) => {
				switch (state.kind) {
					case "Ready": {
						const { hasLocalChanges } = state
						const { edit, data } = props.editor.prepare(state.edit)
						const form = createEntityEdit(
							props.editor.entityId,
							edit.kind === "New"
								? edit
								: { ...edit, onPublishedChanged, hasLocalChanges },
							data,
						)
						if (edit.kind !== "Outdated") return props.children(form)
						return (
							<MergedEditor
								edit={edit}
								hasLocalChanges={hasLocalChanges}
							>
								{props.children(form)}
							</MergedEditor>
						)
					}
					case "Unauthorized": {
						return <AuthRequired />
					}
					case "Forbidden": {
						return (
							<div
								role="alert"
								{...stylex.attrs(styles.container)}
							>
								{t`You do not have permission to edit this correction.`}
							</div>
						)
					}
					case "NotFound": {
						return <NotFound />
					}
				}
			}}
		</Show>
	)
}

export function CorrectionEditBoundary<Data>(
	props: CorrectionEditBoundaryProps<Data>,
) {
	const editor = createMemo(() => props.editor, undefined, {
		equals: (previous, next) =>
			previous.entityId === next.entityId
			&& previous.correctionId === next.correctionId,
	})

	return (
		<SessionGuard>
			<Show
				when={editor()}
				keyed
			>
				{(current) => (
					<CorrectionEditContent editor={current}>
						{props.children}
					</CorrectionEditContent>
				)}
			</Show>
		</SessionGuard>
	)
}
