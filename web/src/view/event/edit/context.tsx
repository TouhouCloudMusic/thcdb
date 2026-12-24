import { createContext, untrack } from "solid-js"
import type { ParentProps } from "solid-js"

import { assertContext } from "~/utils/solid/assertContext"

import type { EventFormStore } from "./comp/types"

type EventEditFormContextValue = {
	formStore: EventFormStore
}

const EventEditFormContext = createContext<EventEditFormContextValue>()

export function EventFormProvider(
	props: ParentProps<{ value: EventEditFormContextValue }>,
) {
	const value = untrack(() => props.value)
	return (
		<EventEditFormContext.Provider value={value}>
			{props.children}
		</EventEditFormContext.Provider>
	)
}

export const useEventForm = () => assertContext(EventEditFormContext)
