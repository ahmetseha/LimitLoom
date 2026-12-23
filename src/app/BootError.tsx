import { useTranslation } from "react-i18next";
import { Button } from "@/design/atoms/Button";

/** Shown instead of an empty window if the core cannot be reached. */
export function BootError() {
  const { t } = useTranslation();
  return (
    <main className="grid content-start justify-items-start gap-3 p-4">
      <h1 className="m-0 text-title font-semibold">{t("boot.title")}</h1>
      <p>{t("errors.shuttingDown")}</p>
      <Button onPress={() => window.location.reload()}>{t("boot.retry")}</Button>
    </main>
  );
}
