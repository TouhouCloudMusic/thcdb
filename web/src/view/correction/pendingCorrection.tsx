import type { FormStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/solid-query"
import type { QueryClient, UseMutationResult } from "@tanstack/solid-query"
import { Link, notFound, useBlocker, useNavigate } from "@tanstack/solid-router"
import { CorrectionMutation } from "@thc/query"
import { Show } from "solid-js"
import type { JSX } from "solid-js"
import type * as v from "valibot"

import { FormComp } from "~/component/atomic/form"
import { showToast } from "~/component/toast"
import { correctionEditPath } from "~/domain/entity/path"
import type { EntityType } from "~/hey-api"
import { getCorrectionEditData } from "~/hey-api"
import { link } from "~/style/link"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { getErrorMessage } from "~/utils/getErrorMessage"

import { DiffEntries } from "./DiffEntries"
import { refreshCorrectionQueries } from "./cache"
import { correctionSubmissionIssue, parseCorrectionEdit } from "./editor"
import type { CorrectionEdit } from "./editor"

const styles = stylex.create({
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
	submissionError: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: px[8],
		gridColumn: "1 / -1",
		overflowWrap: "anywhere",
	},
})

type EntityEdit<Entity, Data> = {
	entity: Entity
	edit: CorrectionEdit
	initialData: Data
}

export type EntityFormProps<Entity, Data> =
	| { type: "new" }
	| ({ type: "edit" } & EntityEdit<Entity, Data>)

export async function loadCorrectionEdit<
	Entity extends { id: number },
	T extends v.GenericSchema<object, object>,
	Data,
>(
	{
		entityType,
		entity,
		revisionCorrectionId,
	}: {
		entityType: EntityType
		entity: Entity
		revisionCorrectionId: number | undefined
	},
	schema: T,
	prepare: (candidate: v.InferOutput<T>) => Promise<Data> | Data,
): Promise<EntityEdit<Entity, Data>> {
	const entityId = entity.id
	const result = await getCorrectionEditData({
		path: correctionEditPath(entityType, entityId),
		query: { correction_id: revisionCorrectionId },
	})
	if (result.response?.status === 404) throw notFound()
	if (result.data === undefined)
		throw new Error(getErrorMessage(result.error), { cause: result.error })

	const edit = parseCorrectionEdit(schema, result.data.data)
	const initialData = await prepare(
		edit.kind === "Edit" ? edit.candidate : edit.basis,
	)
	return {
		entity,
		edit,
		initialData,
	}
}

type SubmissionTarget =
	| { type: "new" }
	| { type: "edit"; entity: { id: number }; edit: CorrectionEdit }

type CorrectionSubmitResult = CorrectionMutation.CorrectionSubmitResult
type Submission = { data: object; description: string }
type EntityMutationParams<TData extends Submission> =
	CorrectionMutation.EntityCorrectionMutationParams<TData>

type EntityFormSubmitConfig<TData extends Submission> = {
	form: Pick<FormStore, "isDirty" | "isSubmitting">
	entityType: EntityType
	target: SubmissionTarget
	mutation: UseMutationResult<
		CorrectionSubmitResult,
		Error,
		EntityMutationParams<TData>
	>
	onCreateSuccess?: (client: QueryClient) => void
}

export function createEntityFormSubmit<TData extends Submission>(
	config: EntityFormSubmitConfig<TData>,
) {
	const { t } = useLingui()
	const navigator = useNavigate()
	const queryClient = useQueryClient()
	const isSubmitting = () =>
		config.form.isSubmitting || config.mutation.isPending

	useBlocker({
		shouldBlockFn() {
			if (!config.form.isDirty || config.mutation.isSuccess) return false

			return !globalThis.confirm(
				t`Are you sure you want to leave this page? Your changes will be lost.`,
			)
		},
	})

	const handleSuccess = async (
		result: CorrectionSubmitResult,
		params: EntityMutationParams<TData>,
	) => {
		await refreshCorrectionQueries(queryClient, {
			correctionId: result.correction_id,
			entityType: config.entityType,
			entityId: result.entity_id,
			includePublishedData: params.type === "Create",
		})
		if (params.type === "Create") config.onCreateSuccess?.(queryClient)
		void navigator({
			to: "/correction/$id",
			params: { id: result.correction_id.toString() },
		})
	}

	const submit = (params: EntityMutationParams<TData>) => {
		config.mutation.mutate(params, {
			onSuccess(result) {
				void handleSuccess(result, params)
			},
			onError(error) {
				if (
					params.type !== "Update"
					|| CorrectionMutation.getSubmissionErrorStatus(error) !== 409
				)
					return
				void refreshCorrectionQueries(queryClient, {
					correctionId: params.submission?.correction_id,
					entityType: config.entityType,
					entityId: params.id,
					includePublishedData: false,
				})
			},
		})
	}

	const handleSubmit = (data: TData) => {
		if (config.mutation.isPending || config.mutation.isSuccess) return

		if (config.target.type === "new") {
			submit({ type: "Create", data })
			return
		}

		const { edit, entity } = config.target
		const issue = correctionSubmissionIssue(config.entityType, edit, data)
		if (issue) {
			showToast({
				tone: "error",
				title:
					issue === "empty"
						? t`Change at least one field before submitting a correction.`
						: t`This revision matches the current correction. Change a field or the description.`,
			})
			return
		}

		submit({
			type: "Update",
			id: entity.id,
			submission: edit.kind === "New" ? undefined : edit.submission,
			data: {
				baseline_snapshot: edit.baseline_snapshot,
				data: data.data,
				description: data.description,
			},
		})
	}

	return {
		handleSubmit,
		isSubmitting,
		mutation: config.mutation,
	}
}

type SubmissionErrorProps = {
	mutation: {
		error: Error | null
		variables?: EntityMutationParams<Submission>
	}
	styles?: StyleXStyles
}

export function CorrectionSubmissionError(props: SubmissionErrorProps) {
	const { t } = useLingui()
	const correctionId = () => {
		const params = props.mutation.variables
		if (params?.type === "Update") return params.submission?.correction_id
	}

	return (
		<Show when={props.mutation.error}>
			{(error) => {
				const conflict = () =>
					CorrectionMutation.getSubmissionErrorStatus(error()) === 409
				return (
					<div
						role="alert"
						{...stylex.attrs(styles.submissionError)}
					>
						<FormComp.ErrorMessage styles={props.styles}>
							{conflict()
								? t`The published data or the correction changed. Review the latest version in a new tab. Your edits are still here.`
								: error().message}
						</FormComp.ErrorMessage>
						<Show when={conflict()}>
							<Show
								when={correctionId()}
								fallback={
									<a
										href={globalThis.location.href}
										target="_blank"
										class={stylex.attrs(link.base, link.withUnderline).class}
									>
										{t`Open the latest published data`}
									</a>
								}
							>
								{(id) => (
									<Link
										to="/correction/$id"
										params={{ id: String(id()) }}
										target="_blank"
										class={stylex.attrs(link.base, link.withUnderline).class}
									>
										{t`Open the latest correction`}
									</Link>
								)}
							</Show>
						</Show>
					</div>
				)
			}}
		</Show>
	)
}

type CorrectionEditBoundaryProps<Entity, Data> = {
	state: EntityEdit<Entity, Data>
	children: (state: EntityEdit<Entity, Data>) => JSX.Element
}

export function CorrectionEditBoundary<Entity, Data>(
	props: CorrectionEditBoundaryProps<Entity, Data>,
) {
	const { t } = useLingui()

	return (
		<Show
			when={props.state}
			keyed
		>
			{(state) => (
				<>
					{state.edit.kind === "Outdated" && (
						<div>
							<p {...stylex.attrs(styles.body, styles.description)}>
								<output>
									{t`The published data differs from the submission baseline. This form starts from the latest published values. Review the previous proposal and reapply the changes you want to keep.`}
								</output>
							</p>
							<h2
								{...stylex.attrs(styles.diffHeading)}
							>{t`Proposed changes`}</h2>
							<DiffEntries changes={state.edit.proposed_changes} />
							<h2
								{...stylex.attrs(styles.diffHeading)}
							>{t`Published data compared with the submission baseline`}</h2>
							<DiffEntries changes={state.edit.upstream_changes} />
						</div>
					)}
					{props.children(state)}
				</>
			)}
		</Show>
	)
}
