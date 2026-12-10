import type {StudentTable} from "$types/StudentTable";
import {scopeStore} from "./scopeStore.svelte";
import {studentStore} from "./studentStore.svelte";
import {studentTagStore} from "./studentTagStore.svelte";

/**
 * 点名池：范围过滤后的活跃学生
 */
class RosterStore {
  get roster(): StudentTable[] {
    const students = studentStore.students;
    if (!scopeStore.isActive) return students.slice();

    const allClasses = scopeStore.isAllClasses;
    const byTags = scopeStore.hasTags;
    return students.filter((student) => {
      if (!allClasses && !scopeStore.matchesClass(student.class_id)) return false;
      if (!byTags) return true;
      return scopeStore.matchesTags(studentTagStore.of(student.id));
    });
  }

  get count() {
    return this.roster.length;
  }
}

export const rosterStore = new RosterStore();
