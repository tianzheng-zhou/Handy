import React from "react";
import { useTranslation } from "react-i18next";
import type { CloudAsrRegion } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { SettingContainer } from "@/components/ui/SettingContainer";
import { SettingsGroup } from "@/components/ui/SettingsGroup";
import { Dropdown } from "@/components/ui/Dropdown";
import { ApiKeyField } from "../PostProcessingSettingsApi/ApiKeyField";

/**
 * Configuration for cloud ASR (Aliyun Bailian / DashScope Qwen-Omni models).
 * Lets the user pick a region and enter the matching API key. Rendered on the
 * Models page since the cloud models appear in the same model list.
 */
export const CloudAsrSettings: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, updateCloudAsrApiKey, isUpdating } =
    useSettings();

  const region = (getSetting("cloud_asr_region") ??
    "beijing") as CloudAsrRegion;
  const apiKeys = getSetting("cloud_asr_api_keys") ?? {};
  const apiKey = apiKeys[region] ?? "";

  const regionOptions = [
    { value: "beijing", label: t("settings.cloudAsr.regions.beijing") },
    { value: "singapore", label: t("settings.cloudAsr.regions.singapore") },
  ];

  return (
    <SettingsGroup
      title={t("settings.cloudAsr.title")}
      description={t("settings.cloudAsr.description")}
    >
      <SettingContainer
        title={t("settings.cloudAsr.region.title")}
        description={t("settings.cloudAsr.region.description")}
        grouped
      >
        <Dropdown
          options={regionOptions}
          selectedValue={region}
          onSelect={(value) =>
            updateSetting("cloud_asr_region", value as CloudAsrRegion)
          }
          disabled={isUpdating("cloud_asr_region")}
          className="min-w-[200px]"
        />
      </SettingContainer>

      <SettingContainer
        title={t("settings.cloudAsr.apiKey.title")}
        description={t("settings.cloudAsr.apiKey.description")}
        grouped
        layout="stacked"
      >
        {/* Remount on region change so the field reflects the per-region key. */}
        <ApiKeyField
          key={region}
          value={apiKey}
          onBlur={(value) => updateCloudAsrApiKey(region, value)}
          disabled={isUpdating(`cloud_asr_api_key:${region}`)}
          placeholder="sk-..."
        />
      </SettingContainer>
    </SettingsGroup>
  );
};
