import type { FormStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import { useBlocker, useNavigate } from "@tanstack/solid-router"
import { createEffect, on } from "solid-js"

import type { EntityDetailType } from "../entityMap"
import type { Submission, SubmissionTarget } from "../model"
import { createSubmission } from "./mutation"
import type { SubmissionMutations } from "./mutation"

type EntityFormSubmitConfig<Data extends object> = {
	form: Pick<FormStore, "isDirty" | "isSubmitting">
	entityType: EntityDetailType
	target: SubmissionTarget
	mutations: SubmissionMutations<Data>
}

export function createEntityFormSubmit<Data extends object>(
	config: EntityFormSubmitConfig<Data>,
) {
	const { t } = useLingui()
	const navigator = useNavigate()
	const submission = createSubmission(
		config.entityType,
		config.target,
		config.mutations,
	)

	createEffect(
		on(submission.correctionId, (correctionId) => {
			if (correctionId === undefined) return
			void navigator({
				to: "/correction/$id",
				params: { id: correctionId.toString() },
			})
		}),
	)

	const isSubmitting = () => config.form.isSubmitting || submission.isPending()

	useBlocker({
		shouldBlockFn() {
			if (!config.form.isDirty || submission.isSuccess()) return false

			return !globalThis.confirm(
				t`Are you sure you want to leave this page? Your changes will be lost.`,
			)
		},
	})

	const handleSubmit = (data: Submission<Data>) => {
		if (submission.isPending() || submission.isSuccess()) return
		submission.submit(data)
	}

	return {
		handleSubmit,
		isSubmitting,
		submissionError: submission.submissionError,
	}
}
