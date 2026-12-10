ALTER TABLE public.image_queue
  DROP CONSTRAINT image_queue_handled_by_null_check,
  ALTER COLUMN status DROP DEFAULT;

ALTER TYPE public."ImageQueueStatus" RENAME TO "ImageQueueStatus_old";

CREATE TYPE public."ImageQueueStatus" AS ENUM (
  'Pending',
  'Approved',
  'Rejected',
  'Cancelled',
  'Reverted'
);

ALTER TABLE public.image_queue
  ALTER COLUMN status TYPE public."ImageQueueStatus"
  USING status::text::public."ImageQueueStatus";

ALTER TABLE public.image_queue
  ALTER COLUMN status SET DEFAULT 'Pending',
  ADD CONSTRAINT image_queue_handled_by_null_check CHECK (
    (handled_by IS NULL) = (status = 'Pending'::public."ImageQueueStatus")
  ),
  ADD COLUMN reverted_at timestamptz,
  ADD COLUMN reverted_by integer REFERENCES public."user" (id);

DROP TYPE public."ImageQueueStatus_old";

ALTER TABLE public.notification_event
  DROP CONSTRAINT ck_notification_event_reference_shape;

ALTER TYPE public."NotificationEventType" RENAME TO "NotificationEventType_old";

CREATE TYPE public."NotificationEventType" AS ENUM (
  'CorrectionReviewRequested',
  'CorrectionUpdated',
  'CorrectionApproved',
  'CorrectionRejected',
  'CommentCreated',
  'UserFollowed',
  'CollectionFollowed',
  'CollectionItemAdded',
  'ImageQueueApproved',
  'ImageQueueRejected',
  'ImageQueueReverted',
  'AccountRoleChanged'
);

ALTER TABLE public.notification_event
  ALTER COLUMN event_type TYPE public."NotificationEventType"
  USING event_type::text::public."NotificationEventType";

ALTER TABLE public.notification_event
  ADD CONSTRAINT ck_notification_event_reference_shape CHECK (
    (
      event_type IN (
        'CorrectionReviewRequested',
        'CorrectionUpdated',
        'CorrectionApproved',
        'CorrectionRejected'
      )
      AND correction_id IS NOT NULL
      AND image_queue_id IS NULL
      AND comment_thread_id IS NULL
      AND comment_id IS NULL
      AND target_user_id IS NULL
      AND user_collection_id IS NULL
    )
    OR (
      event_type = 'CommentCreated'
      AND correction_id IS NULL
      AND image_queue_id IS NULL
      AND target_user_id IS NULL
      AND user_collection_id IS NULL
    )
    OR (
      event_type IN ('UserFollowed', 'AccountRoleChanged')
      AND correction_id IS NULL
      AND image_queue_id IS NULL
      AND comment_thread_id IS NULL
      AND comment_id IS NULL
      AND target_user_id IS NOT NULL
      AND user_collection_id IS NULL
    )
    OR (
      event_type IN ('CollectionFollowed', 'CollectionItemAdded')
      AND correction_id IS NULL
      AND image_queue_id IS NULL
      AND comment_thread_id IS NULL
      AND comment_id IS NULL
      AND target_user_id IS NULL
    )
    OR (
      event_type IN (
        'ImageQueueApproved',
        'ImageQueueRejected',
        'ImageQueueReverted'
      )
      AND correction_id IS NULL
      AND image_queue_id IS NOT NULL
      AND comment_thread_id IS NULL
      AND comment_id IS NULL
      AND target_user_id IS NULL
      AND user_collection_id IS NULL
    )
  );

DROP TYPE public."NotificationEventType_old";
