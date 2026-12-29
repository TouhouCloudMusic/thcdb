import type { EditReferenceNamedReference } from "~/hey-api"

interface InvalidReference extends Extract<
	EditReferenceNamedReference,
	{ kind: "Unresolved" }
> {
	id: number
}

export type Reference<T> = (T & { kind?: "Resolved" }) | InvalidReference
