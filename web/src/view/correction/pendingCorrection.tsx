import type { FormStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/solid-query"
import type { QueryClient, UseMutationResult } from "@tanstack/solid-query"
import { Link, useBlocker, useNavigate } from "@tanstack/solid-router"
import { CorrectionMutation } from "@thc/query"
import { Show } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import type { EntityType } from "~/hey-api"
import { link } from "~/style/link"
import { px } from "~/style/tokens.stylex"

import { refreshCorrectionQueries } from "./cache"
import type { SubmissionTarget } from "./model"

const styles = stylex.create({
	submissionError: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: px[8],
		gridColumn: "1 / -1",
		overflowWrap: "anywhere",
	},
})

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

		const { edit, entityId } = config.target

		submit({
			type: "Update",
			id: entityId,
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
