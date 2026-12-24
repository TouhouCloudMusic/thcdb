import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import { linkOptions } from "@tanstack/solid-router"
import { createEffect, createMemo, on } from "solid-js"

import { showToast } from "~/component/toast"
import { hasUserPermission } from "~/domain/user/authorization"
import { USER_PERMISSION_NAMES } from "~/domain/user/constants"
import type {
	CorrectionDecision,
	CorrectionDetail,
	CorrectionDiffEntry,
	ReviewIssue,
} from "~/hey-api"
import {
	compareCorrectionsOptions,
	getCorrectionOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { useCurrentUser } from "~/state/user"
import { ready } from "~/type/asyncData"
import type { AsyncData } from "~/type/asyncData"

import { entityEditRoute } from "./entityMap"
import { useCorrectionModeration } from "./useCorrectionModeration"

function correctionEditLink(correction: CorrectionDetail) {
	const entityType = correction.entity_type
	if (entityType === "SongLyrics" || entityType === "CreditRole") return

	return linkOptions({
		to: entityEditRoute(entityType),
		params: { id: correction.entity_id.toString() },
		search: { correctionId: correction.id },
	})
}

type DecisionHandler = (() => void) | undefined

type SubmissionActions = {
	submissionId: number
	editLink: ReturnType<typeof correctionEditLink>
	close: DecisionHandler
}

export type CorrectionActionsModel =
	| (SubmissionActions & { role: "author" })
	| (SubmissionActions & { role: "moderator"; approve: DecisionHandler })

export type CorrectionReviewModel = {
	upstreamChanges: CorrectionDiffEntry[] | undefined
	issues: ReviewIssue[]
	errorMessage: string | undefined
	actions: CorrectionActionsModel | undefined
}

type ChangeError = { reason: "request" | "submissionMismatch" }
export type ChangeState = AsyncData<CorrectionDiffEntry[], ChangeError>

export function useCorrectionDetail(props: {
	correctionId: number
	compareId?: number | null
}) {
	const { t } = useLingui()
	const user = useCurrentUser()
	const moderation = useCorrectionModeration()

	const detail = useQuery(() => ({
		...getCorrectionOptions({ path: { id: props.correctionId } }),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: (_error, query) => query.state.data === undefined,
	}))

	const compareId = createMemo(() => {
		const id = props.compareId
		if (id && id !== props.correctionId) return id
	})

	const comparison = createMemo(
		on(compareId, (baseId) => {
			if (baseId === undefined) return

			return useQuery(() => ({
				...compareCorrectionsOptions({
					path: { id1: baseId, id2: props.correctionId },
				}),
				select: (response) => response.data,
				reconcile: false,
				throwOnError: false,
			}))
		}),
	)

	const refreshing = () => detail.isFetching || comparison()?.isFetching
	const refresh = () => {
		void detail.refetch()
		void comparison()?.refetch()
	}

	const unavailable = (reason: ChangeError["reason"]): ChangeState =>
		refreshing() ? { kind: "loading" } : { kind: "error", reason }

	const changes = createMemo<ChangeState>(() => {
		const correction = detail.data
		if (!correction) return unavailable("request")

		const query = comparison()
		if (!query) {
			if (detail.isError) return unavailable("request")
			return ready(correction.proposed_changes)
		}

		if (query.isPending) return unavailable("request")

		const diff = query.data
		if (
			!diff
			|| diff.base_correction_id !== compareId()
			|| diff.target_correction_id !== props.correctionId
		) {
			return unavailable("request")
		}

		if (diff.target_submission_id !== correction.latest_submission_id) {
			return unavailable("submissionMismatch")
		}

		if (detail.isError || query.isError) return unavailable("request")

		return ready(diff.changes)
	})

	createEffect((retried: boolean) => {
		if (refreshing() || moderation.isPending()) return retried

		const state = changes()
		const submissionMismatch =
			state.kind === "error" && state.reason === "submissionMismatch"
		if (!submissionMismatch) return false
		if (retried) return true

		showToast({
			tone: "error",
			title: t`The correction changed. Refreshing the comparison.`,
		})
		refresh()
		return true
	}, false)

	const actionsFor = (
		correction: CorrectionDetail,
		approvalBlocked: boolean,
	): CorrectionActionsModel | undefined => {
		const canManage = hasUserPermission(
			user.authorization,
			USER_PERMISSION_NAMES.CorrectionManage,
		)
		const isAuthor = correction.users.some(
			(participant) =>
				participant.role === "Author" && participant.id === user.profile?.id,
		)
		if (!canManage && !isAuthor) return

		const submissionId = correction.latest_submission_id
		const submit = (decision: CorrectionDecision) => {
			if (detail.data?.latest_submission_id !== submissionId) return

			moderation.decide({
				correctionId: correction.id,
				submissionId,
				entityId: correction.entity_id,
				entityType: correction.entity_type,
				decision,
			})
		}

		const canDecide = !moderation.isPending() && changes().kind === "ready"
		const submission = {
			submissionId,
			editLink: correctionEditLink(correction),
			close: canDecide ? () => submit("Close") : undefined,
		}
		if (!canManage) return { role: "author", ...submission }

		const canApprove = canDecide && !approvalBlocked
		return {
			role: "moderator",
			...submission,
			approve: canApprove ? () => submit("Approve") : undefined,
		}
	}

	const review = createMemo<CorrectionReviewModel | undefined>(() => {
		const correction = detail.data
		if (correction?.status !== "Pending") return

		const upstream = correction.review?.upstream_changes
		const upstreamChanges = upstream?.length ? upstream : undefined
		const issues = correction.review?.issues ?? []
		const approvalBlocked = upstreamChanges !== undefined || issues.length > 0

		return {
			upstreamChanges,
			issues,
			errorMessage: moderation.errorMessage(),
			actions: actionsFor(correction, approvalBlocked),
		}
	})

	return {
		correction: () => detail.data,
		updatedAt: () => detail.dataUpdatedAt,
		compareId,
		changes,
		refresh,
		review,
	}
}
