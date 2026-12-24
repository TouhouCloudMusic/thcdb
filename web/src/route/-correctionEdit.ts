import { notFound, SearchParamError } from "@tanstack/solid-router"
import * as v from "valibot"

import { EntityId } from "~/domain/shared/schema"
import { NotFound } from "~/view/NotFound"

import { loadEntityId } from "./-entityId"

export const correctionEditRouteOptions = {
	beforeLoad: loadEntityId,
	validateSearch: v.object({ correctionId: v.optional(EntityId) }),
	notFoundComponent: NotFound,
	onError(error: unknown) {
		if (error instanceof SearchParamError) throw notFound()
	},
}
