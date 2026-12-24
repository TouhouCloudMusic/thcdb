import type { FormStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/solid-query"
import type { QueryClient, UseMutationResult } from "@tanstack/solid-query"
import { Link, notFound, useBlocker, useNavigate } from "@tanstack/solid-router"
import { CorrectionMutation } from "@thc/query"
import { createSignal, Show } from "solid-js"
import type { JSX, ParentProps } from "solid-js"
import * as v from "valibot"

import { Button, buttonStyleAttrs } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { showToast } from "~/component/toast"
import { correctionEditPath, entityPath } from "~/domain/entity/path"
import type { EntityType } from "~/hey-api"
import {
	getCorrectionEditDataOptions,
	pendingCorrectionOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { palette } from "~/style/color/palette.stylex"
import { link } from "~/style/link"
import { surfaceStyles } from "~/style/primitives"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"

import { DiffEntries } from "./DiffEntries"
import { refreshCorrectionQueries } from "./cache"
import { correctionSubmissionIssue, parseCorrectionEdit } from "./editor"
import type { CorrectionEdit } from "./editor"

const styles = stylex.create({
	loading: {
		display: "flex",
		minHeight: px[384],
		alignItems: "center",
		justifyContent: "center",
		paddingTop: px[32],
		paddingRight: px[32],
		paddingBottom: px[32],
		paddingLeft: px[32],
	},
	card: {
		width: "100%",
		maxWidth: px[448],
		overflow: "hidden",
		borderTopWidth: "1px",
		borderTopStyle: "solid",
		borderRightWidth: "1px",
		borderRightStyle: "solid",
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderLeftWidth: "1px",
		borderLeftStyle: "solid",
		borderColor: palette.slate[300],
		paddingTop: 0,
		paddingRight: 0,
		paddingBottom: 0,
		paddingLeft: 0,
		boxShadow: "0 1px 2px 0 rgb(0 0 0 / 0.05)",
	},
	header: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		borderColor: palette.slate[300],
		paddingLeft: px[16],
		paddingRight: px[16],
		paddingTop: px[12],
		paddingBottom: px[12],
	},
	title: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		fontWeight: 500,
		letterSpacing: ".05em",
		color: palette.slate[600],
		textTransform: "uppercase",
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
	submissionError: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: px[8],
		gridColumn: "1 / -1",
		overflowWrap: "anywhere",
	},
	actions: {
		marginTop: px[16],
		display: "flex",
		flexWrap: "wrap",
		justifyContent: "flex-end",
		gap: px[8],
	},
})

type PendingCorrectionNoticeProps = {
	correctionId: number
	onBack: () => void
}

type PendingCorrectionBoundaryProps = ParentProps<{
	correctionId?: number | null
	onBack?: () => void
}>

export const pendingCorrectionEditSearchSchema = v.object({
	correctionId: v.fallback(v.optional(v.number()), undefined),
})

function pendingCorrectionQuery(entityType: EntityType, entityId: number) {
	return pendingCorrectionOptions({
		path: entityPath(entityType, entityId),
	})
}

export async function invalidatePendingCorrection(
	queryClient: QueryClient,
	entityType: EntityType,
	entityId: number,
) {
	const query = pendingCorrectionQuery(entityType, entityId)
	await queryClient.invalidateQueries({
		queryKey: query.queryKey,
		refetchType: "none",
	})
}

export async function fetchLatestPendingCorrectionId(
	queryClient: QueryClient,
	entityType: EntityType,
	entityId: number,
) {
	const query = pendingCorrectionQuery(entityType, entityId)

	await invalidatePendingCorrection(queryClient, entityType, entityId)
	const response = await queryClient.fetchQuery(query)

	return response.data
}

export function getEditSearchDeps({
	search,
}: {
	search: v.InferOutput<typeof pendingCorrectionEditSearchSchema>
}) {
	return {
		correctionId: search.correctionId,
	}
}

type EntityEdit<Entity, Data> = {
	entity: Entity
	edit: CorrectionEdit
	initialData: Data
}

type EditState<Entity, Data> =
	| { kind: "Blocked"; correctionId: number }
	| ({ kind: "Ready" } & EntityEdit<Entity, Data>)

export type EntityFormProps<Entity, Data> =
	| { type: "new" }
	| ({ type: "edit" } & EntityEdit<Entity, Data>)

export async function ensurePendingCorrectionEditable<
	Entity extends { id: number },
	T extends v.GenericSchema<object, object>,
	Data,
>(
	queryClient: QueryClient,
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
): Promise<EditState<Entity, Data>> {
	const entityId = entity.id
	const pendingId = await fetchLatestPendingCorrectionId(
		queryClient,
		entityType,
		entityId,
	)
	if (
		revisionCorrectionId !== undefined
		&& pendingId !== revisionCorrectionId
	) {
		throw notFound()
	}
	if (revisionCorrectionId === undefined && pendingId != null) {
		return { kind: "Blocked", correctionId: pendingId }
	}

	const { data } = await queryClient.fetchQuery({
		...getCorrectionEditDataOptions({
			path: correctionEditPath(entityType, entityId),
			query: { correction_id: revisionCorrectionId },
		}),
		staleTime: 0,
	})
	const edit = parseCorrectionEdit(schema, data)
	const initialData = await prepare(
		edit.kind === "Edit" ? edit.candidate : edit.basis,
	)
	return {
		kind: "Ready",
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
	const [pendingCorrectionId, setPendingCorrectionId] = createSignal<number>()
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
		if (result.kind === "Conflict") {
			setPendingCorrectionId(result.correction_id)
			return
		}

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
		pendingCorrectionId,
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

export function PendingCorrectionBoundary(
	props: PendingCorrectionBoundaryProps,
) {
	const onBack = () => {
		if (props.onBack) {
			props.onBack()
		} else {
			globalThis.history.back()
		}
	}

	return (
		<Show
			when={props.correctionId}
			fallback={props.children}
		>
			{(correctionId) => (
				<div {...stylex.attrs(styles.loading)}>
					<PendingCorrectionNoticePanel
						correctionId={correctionId()}
						onBack={onBack}
					/>
				</div>
			)}
		</Show>
	)
}

export function PendingCorrectionNoticePanel(
	props: PendingCorrectionNoticeProps,
) {
	const { t } = useLingui()

	return (
		<div {...stylex.attrs(surfaceStyles.card, styles.card)}>
			<div {...stylex.attrs(styles.header)}>
				<span {...stylex.attrs(styles.title)}>
					{t`Pending correction exists`}
				</span>
			</div>
			<div {...stylex.attrs(styles.body)}>
				<p {...stylex.attrs(styles.description)}>
					{t`This entity already has a pending correction. You can review that correction or go back.`}
				</p>
				<div {...stylex.attrs(styles.actions)}>
					<Button
						onClick={props.onBack}
						appearance="soft"
						tone="gray"
						size="sm"
					>
						{t`Back`}
					</Button>
					<Link
						to="/correction/$id"
						params={{ id: props.correctionId.toString() }}
						{...buttonStyleAttrs({ appearance: "solid", size: "sm" })}
					>
						{t`View correction`}
					</Link>
				</div>
			</div>
		</div>
	)
}

type CorrectionEditBoundaryProps<Entity, Data> = {
	state: EditState<Entity, Data>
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
			{(state) => {
				if (state.kind === "Blocked") {
					return <PendingCorrectionBoundary correctionId={state.correctionId} />
				}

				return (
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
				)
			}}
		</Show>
	)
}
