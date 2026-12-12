import type {StudentTable} from "$types/StudentTable";
import {scopeStore} from "./scopeStore.svelte";
import {studentStore} from "./studentStore.svelte";
import {studentTagStore} from "./studentTagStore.svelte";

/**
 * 点名池：范围过滤后的活跃学生
 */
class RosterStore {
  get roster(): StudentTable[] {
    const byTags = scopeStore.hasTags;
    return studentStore.students.filter((student) => {
      if (!scopeStore.matchesClass(student.class_id)) return false;
      if (!byTags) return true;
      return scopeStore.matchesTags(studentTagStore.of(student.id));
    });
  }

  get count() {
    return this.roster.length;
  }
}

export const rosterStore = new RosterStore();
