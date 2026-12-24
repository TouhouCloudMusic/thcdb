import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { createMemo, createResource, onCleanup, Show } from "solid-js"
import type { JSX } from "solid-js"

import { SessionGuard, AuthRequired } from "~/component/route"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { NotFound } from "~/view/NotFound"

import { DiffEntries } from "./DiffEntries"
import type { CorrectionEditor } from "./editor"
import type { CorrectionEdit, EntityEdit } from "./model"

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
	body: {
		paddingLeft: px[16],
		paddingRight: px[16],
		paddingTop: px[16],
		paddingBottom: px[16],
	},
	description: {
		fontSize: fontSizes.sm,
		lineHeight: "1.5rem",
		color: colors.textSecondary,
	},
	diffHeading: {
		paddingInline: px[16],
		paddingBlock: px[12],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		fontWeight: 500,
		color: colors.textPrimary,
		backgroundColor: colors.backgroundSecondary,
	},
})

function OutdatedChanges(props: {
	edit: Extract<CorrectionEdit, { kind: "Outdated" }>
}) {
	const { t } = useLingui()
	return (
		<div>
			<p {...stylex.attrs(styles.body, styles.description)}>
				<output>
					{t`The published data differs from the submission baseline. This form starts from the latest published values. Review the previous proposal and reapply the changes you want to keep.`}
				</output>
			</p>
			<h2 {...stylex.attrs(styles.diffHeading)}>{t`Proposed changes`}</h2>
			<DiffEntries changes={props.edit.proposed_changes} />
			<h2
				{...stylex.attrs(styles.diffHeading)}
			>{t`Published data compared with the submission baseline`}</h2>
			<DiffEntries changes={props.edit.upstream_changes} />
		</div>
	)
}

type CorrectionEditBoundaryProps<Data> = {
	editor: CorrectionEditor<Data>
	children: (form: EntityEdit<Data>) => JSX.Element
}

function CorrectionEditContent<Data>(props: CorrectionEditBoundaryProps<Data>) {
	const { t } = useLingui()
	const controller = new AbortController()
	onCleanup(() => controller.abort())

	const [result] = createResource(() => props.editor.load(controller.signal))

	return (
		<Show
			when={result()}
			keyed
			fallback={<div {...stylex.attrs(styles.container)}>{t`Loading...`}</div>}
		>
			{(state) => {
				switch (state.kind) {
					case "Ready": {
						return (
							<>
								{state.form.edit.kind === "Outdated" && (
									<OutdatedChanges edit={state.form.edit} />
								)}
								{props.children(state.form)}
							</>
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
